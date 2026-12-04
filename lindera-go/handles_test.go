package lindera

import (
	"errors"
	"runtime"
	"sync"
	"testing"
	"time"
)

// counts are the numbers of the handles of a tokenizer.
func counts(h *handles) (all, idle, lent int) {
	h.mu.Lock()
	defer h.mu.Unlock()
	return len(h.all), len(h.idle), h.lent
}

// borrowed borrows a handle for a test, which gives it back with the function
// that is returned. A test that ends before it does (a failure) gives the
// handle back then: Close, which the test also runs when it ends, waits for
// every handle that is lent.
func borrowed(t *testing.T, h *handles) (handle, func()) {
	t.Helper()
	got, err := h.borrow()
	if err != nil {
		t.Fatal(err)
	}
	var once sync.Once
	giveBack := func() { once.Do(func() { h.giveBack(got) }) }
	t.Cleanup(giveBack)
	return got, giveBack
}

// waitForACallThatWaits returns when a call is waiting for a handle.
func waitForACallThatWaits(t *testing.T, h *handles) {
	t.Helper()
	deadline := time.Now().Add(10 * time.Second)
	for {
		h.mu.Lock()
		waiting := h.waiting
		h.mu.Unlock()
		if waiting > 0 {
			return
		}
		if time.Now().After(deadline) {
			t.Fatalf("no call is waiting for a handle")
		}
		time.Sleep(time.Millisecond)
	}
}

// A call that finds no handle free gets a copy, which is kept for the next
// calls: the handles are as many as the calls that ran at the same time.
func TestHandlesAreCopiedWhenNoneIsFree(t *testing.T) {
	tokenizer := testTokenizer(t)
	h := tokenizer.handles
	h.limit = 3
	if all, idle, lent := counts(h); all != 1 || idle != 1 || lent != 0 {
		t.Fatalf("a new tokenizer has %d handles, %d idle, %d lent", all, idle, lent)
	}

	first, giveBackFirst := borrowed(t, h)
	if first != h.first {
		t.Errorf("the first handle that is lent is not the one the tokenizer was made with")
	}
	second, giveBackSecond := borrowed(t, h)
	if second == first {
		t.Fatalf("two calls were lent the same handle")
	}
	if all, idle, lent := counts(h); all != 2 || idle != 0 || lent != 2 {
		t.Errorf("with two calls: %d handles, %d idle, %d lent", all, idle, lent)
	}

	giveBackSecond()
	giveBackFirst()
	// The handles that exist are lent again: no copy is made.
	again, giveBackAgain := borrowed(t, h)
	if again != first && again != second {
		t.Errorf("a handle was made though one was free")
	}
	giveBackAgain()
	if all, idle, lent := counts(h); all != 2 || idle != 2 || lent != 0 {
		t.Errorf("after the calls: %d handles, %d idle, %d lent", all, idle, lent)
	}
}

// At the limit a call waits for a handle that comes back.
func TestHandlesAreNotMoreThanTheLimit(t *testing.T) {
	tokenizer := testTokenizer(t)
	h := tokenizer.handles
	h.limit = 2
	first, giveBackFirst := borrowed(t, h)
	_, giveBackSecond := borrowed(t, h)

	lent := make(chan handle, 1)
	go func() {
		third, err := h.borrow()
		if err != nil {
			t.Errorf("borrow: %v", err)
			return
		}
		lent <- third
	}()
	select {
	case third := <-lent:
		h.giveBack(third)
		t.Fatalf("a third handle was lent beyond the limit of 2")
	case <-time.After(200 * time.Millisecond):
	}
	waitForACallThatWaits(t, h)
	if all, _, _ := counts(h); all != 2 {
		t.Fatalf("%d handles exist beyond the limit of 2", all)
	}

	giveBackFirst()
	select {
	case third := <-lent:
		if third != first {
			t.Errorf("the call that waited did not get the handle that came back")
		}
		h.giveBack(third)
	case <-time.After(10 * time.Second):
		t.Fatalf("the call that waited did not get a handle")
	}
	giveBackSecond()
}

// Close waits for the calls that are running, and a call that waits for a
// handle fails when the tokenizer is closed.
func TestCloseWaitsForTheCallsThatAreRunning(t *testing.T) {
	tokenizer := testTokenizer(t)
	h := tokenizer.handles
	h.limit = 1
	_, giveBack := borrowed(t, h)

	waiting := make(chan error, 1)
	go func() {
		got, err := h.borrow()
		if err == nil {
			h.giveBack(got)
		}
		waiting <- err
	}()
	// Close starts after the call waits: it has to wake the call.
	waitForACallThatWaits(t, h)
	closed := make(chan struct{})
	go func() {
		tokenizer.Close()
		close(closed)
	}()

	// The call that waits fails as soon as Close starts.
	select {
	case err := <-waiting:
		if !errors.Is(err, ErrClosed) {
			t.Errorf("the call that waited got %v, want ErrClosed", err)
		}
	case <-time.After(10 * time.Second):
		t.Fatalf("the call that waited was not woken by Close")
	}
	// Close does not return while a handle is lent.
	select {
	case <-closed:
		t.Fatalf("Close returned while a call was using a handle")
	case <-time.After(200 * time.Millisecond):
	}
	giveBack()
	select {
	case <-closed:
	case <-time.After(10 * time.Second):
		t.Fatalf("Close did not return after the handle came back")
	}
	if all, idle, lent := counts(h); all != 0 || idle != 0 || lent != 0 {
		t.Errorf("after Close: %d handles, %d idle, %d lent", all, idle, lent)
	}
}

// Goroutines that tokenize while another closes the tokenizer get their
// tokens or ErrClosed, and nothing else.
func TestCloseWhileGoroutinesTokenize(t *testing.T) {
	tokenizer := testTokenizer(t)
	var group sync.WaitGroup
	start := make(chan struct{})
	for range 8 {
		group.Go(func() {
			<-start
			for range 200 {
				tokens, err := tokenizer.Tokenize("すもももももももものうち")
				if errors.Is(err, ErrClosed) {
					return
				}
				if err != nil || len(tokens) != 7 {
					t.Errorf("Tokenize = %d tokens, %v", len(tokens), err)
					return
				}
			}
		})
	}
	close(start)
	runtime.Gosched()
	tokenizer.Close()
	group.Wait()
	if _, err := tokenizer.Tokenize("東京都"); !errors.Is(err, ErrClosed) {
		t.Errorf("err = %v, want ErrClosed", err)
	}
}

// A tokenizer that is not closed is freed when it is no longer reachable.
func TestATokenizerThatIsNotClosedIsFreed(t *testing.T) {
	// The handles are an allocation of their own, which does not keep the
	// tokenizer reachable.
	var h *handles
	func() {
		tokenizer, err := NewTokenizerBuilder().SetDictionary(testDictionary(t)).Build()
		if err != nil {
			t.Fatal(err)
		}
		if _, err := tokenizer.Tokenize("東京都"); err != nil {
			t.Fatal(err)
		}
		h = tokenizer.handles
	}()
	deadline := time.Now().Add(10 * time.Second)
	for {
		runtime.GC()
		h.mu.Lock()
		freed := h.closed && h.all == nil
		h.mu.Unlock()
		if freed {
			return
		}
		if time.Now().After(deadline) {
			t.Fatalf("the handles of a tokenizer that is unreachable were not freed")
		}
		time.Sleep(10 * time.Millisecond)
	}
}
