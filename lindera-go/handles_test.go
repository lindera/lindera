package lindera

import (
	"errors"
	"reflect"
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

// batchTurn takes the turn of the calls that tokenize several texts, for a
// test, which ends the turn with the function that is returned. A test that
// ends before it does (a failure) ends the turn then: Close waits for it.
func batchTurn(t *testing.T, h *handles) func() {
	t.Helper()
	got, err := h.borrowForBatch()
	if err != nil {
		t.Fatal(err)
	}
	if got != h.first {
		t.Errorf("a batch was not given the handle the tokenizer was made with")
	}
	var once sync.Once
	end := func() { once.Do(h.giveBackBatch) }
	t.Cleanup(end)
	return end
}

// waitForABatchThatWaits returns when a call is waiting for its turn to
// tokenize several texts.
func waitForABatchThatWaits(t *testing.T, h *handles) {
	t.Helper()
	deadline := time.Now().Add(10 * time.Second)
	for {
		h.mu.Lock()
		waiting := h.batchWaiting
		h.mu.Unlock()
		if waiting > 0 {
			return
		}
		if time.Now().After(deadline) {
			t.Fatalf("no call is waiting for its turn to tokenize several texts")
		}
		time.Sleep(time.Millisecond)
	}
}

// The calls that tokenize several texts take turns: one that starts while
// another runs waits for it. A call that tokenizes one text does not wait
// for them.
func TestBatchesTakeTurns(t *testing.T) {
	tokenizer := testTokenizer(t)
	h := tokenizer.handles
	end := batchTurn(t, h)

	done := make(chan error, 1)
	go func() {
		batch, err := tokenizer.TokenizeBatch(batchTexts)
		if err == nil && len(batch) != len(batchTexts) {
			err = errors.New("the batch has not a list for each text")
		}
		done <- err
	}()
	waitForABatchThatWaits(t, h)
	select {
	case err := <-done:
		t.Fatalf("a batch ran while another had the turn: %v", err)
	case <-time.After(200 * time.Millisecond):
	}
	// One text is tokenized meanwhile.
	if tokens, err := tokenizer.Tokenize("東京都"); err != nil || len(tokens) != 2 {
		t.Errorf("Tokenize while a batch has the turn = %d tokens, %v", len(tokens), err)
	}

	end()
	select {
	case err := <-done:
		if err != nil {
			t.Errorf("the batch that waited: %v", err)
		}
	case <-time.After(10 * time.Second):
		t.Fatalf("the batch that waited did not run after the turn ended")
	}
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.batching || h.batchWaiting != 0 {
		t.Errorf("after the batches: batching = %v, %d waiting", h.batching, h.batchWaiting)
	}
}

// Close waits for the call that is tokenizing several texts, and a call that
// waits for its turn fails when the tokenizer is closed.
func TestCloseWaitsForTheBatchThatIsRunning(t *testing.T) {
	tokenizer := testTokenizer(t)
	h := tokenizer.handles
	end := batchTurn(t, h)

	waiting := make(chan error, 1)
	go func() {
		_, err := tokenizer.TokenizeSurfacesBatch(batchTexts)
		waiting <- err
	}()
	// Close starts after the call waits: it has to wake the call.
	waitForABatchThatWaits(t, h)
	closed := make(chan struct{})
	go func() {
		tokenizer.Close()
		close(closed)
	}()

	select {
	case err := <-waiting:
		if !errors.Is(err, ErrClosed) {
			t.Errorf("the batch that waited got %v, want ErrClosed", err)
		}
	case <-time.After(10 * time.Second):
		t.Fatalf("the batch that waited was not woken by Close")
	}
	// Close does not return while a batch has the turn.
	select {
	case <-closed:
		t.Fatalf("Close returned while a batch was running")
	case <-time.After(200 * time.Millisecond):
	}
	end()
	select {
	case <-closed:
	case <-time.After(10 * time.Second):
		t.Fatalf("Close did not return after the batch was done")
	}
}

// A call on several texts that panics (a check of cgo does) ends its turn:
// the next batch runs, and Close does not wait for a call that is gone.
func TestABatchThatPanicsEndsItsTurn(t *testing.T) {
	tokenizer := testTokenizer(t)
	testBatchThatPanics(t, tokenizer, batchTexts)
	h := tokenizer.handles
	h.mu.Lock()
	batching := h.batching
	h.mu.Unlock()
	if batching {
		// The turn is ended here, for Close, which the test runs when
		// it ends, to return.
		h.giveBackBatch()
		t.Fatalf("the turn of the batch that panicked did not end")
	}
	if batch, err := tokenizer.TokenizeBatch(batchTexts); err != nil || len(batch) != len(batchTexts) {
		t.Errorf("TokenizeBatch after a batch that panicked = %d lists, %v", len(batch), err)
	}
}

// Goroutines tokenize several texts, and one text, with one tokenizer at the
// same time.
func TestGoroutinesTokenizeBatchesWithOneTokenizer(t *testing.T) {
	tokenizer := testTokenizer(t)
	want, err := tokenizer.TokenizeBatch(batchTexts)
	if err != nil {
		t.Fatal(err)
	}
	var group sync.WaitGroup
	for i := range 8 {
		group.Go(func() {
			for range 20 {
				if i%2 == 0 {
					got, err := tokenizer.TokenizeBatch(batchTexts, WithMaxThreads(2))
					if err != nil || !reflect.DeepEqual(got, want) {
						t.Errorf("TokenizeBatch of a goroutine: %d lists, %v", len(got), err)
						return
					}
					continue
				}
				got, err := tokenizer.Tokenize(batchTexts[2])
				if err != nil || !reflect.DeepEqual(got, want[2]) {
					t.Errorf("Tokenize of a goroutine: %d tokens, %v", len(got), err)
					return
				}
			}
		})
	}
	group.Wait()
	h := tokenizer.handles
	h.mu.Lock()
	defer h.mu.Unlock()
	if h.batching || h.batchWaiting != 0 || h.lent != 0 {
		t.Errorf("after the goroutines: batching = %v, %d waiting, %d lent", h.batching, h.batchWaiting, h.lent)
	}
}
