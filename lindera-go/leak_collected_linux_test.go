//go:build linux && !race

package lindera

import (
	"runtime"
	"runtime/debug"
	"testing"
	"time"
)

// A metadata and a schema have no Close: a cleanup frees them when they are
// no longer reachable, as it frees a filter that is not closed. These tests
// make many of them, and fail when the memory of the process has grown by
// what they would take if none were freed.
//
// They are not built under the race detector, which keeps memory of its own
// for each cleanup: the memory then grows by a fourth of what the objects
// take, freed or not. The tests run without it, in the other runs of
// scripts/test_lindera_go.sh.

// growthWhileCollecting is how much the resident memory grows over calls
// that make objects the garbage collector frees: an object without Close is
// freed by a cleanup, which runs some time after the collection that found
// the object unreachable. It collects after so many calls (every), so that
// the memory of the objects that were freed is used for the next ones, and
// the memory grows by what a few calls make: fewer calls for larger objects.
// Without the cleanups it grows by what all the calls make. (Collecting once,
// after the calls, would tell nothing: the allocator of C keeps what is
// freed, and the resident memory stays.)
func growthWhileCollecting(t *testing.T, calls, every int, call func()) int64 {
	t.Helper()
	collect := func() {
		// The cleanups run on goroutines of their own, after the
		// collection. Each of the two rounds waits for the cleanup of
		// an object of its own: when the second has run, those the
		// first collection queued have had their turn.
		for range 2 {
			done := make(chan struct{})
			mark := new(*int)
			runtime.AddCleanup(mark, func(done chan struct{}) { close(done) }, done)
			mark = nil
			runtime.GC()
			select {
			case <-done:
			case <-time.After(10 * time.Second):
				t.Fatalf("the cleanup of an unreachable object did not run in ten seconds")
			}
		}
	}
	// As many calls run first: the threads the cleanups run on free the
	// memory, and the allocator of C needs that long to have, for each
	// thread, the memory it uses again.
	for i := range calls {
		call()
		if i%every == every-1 {
			collect()
		}
	}
	collect()
	debug.FreeOSMemory()
	before := residentMemory(t)
	for i := range calls {
		call()
		if i%every == every-1 {
			collect()
		}
	}
	collect()
	debug.FreeOSMemory()
	return residentMemory(t) - before
}

// A metadata and a schema have no Close: they are freed when they are no
// longer reachable.
func TestMetadataAndSchemasAreFreedWhenUnreachable(t *testing.T) {
	names := []string{"surface", "left_context_id", "right_context_id", "cost", "part_of_speech", "reading"}
	const calls = 30000
	grown := growthWhileCollecting(t, calls, 500, func() {
		metadata, err := NewMetadata()
		if err != nil {
			t.Fatal(err)
		}
		if _, err := metadata.DictionarySchema(); err != nil {
			t.Fatal(err)
		}
		if _, err := metadata.UserDictionarySchema(); err != nil {
			t.Fatal(err)
		}
		if _, err := NewSchema(names); err != nil {
			t.Fatal(err)
		}
		if _, err := DefaultSchema(); err != nil {
			t.Fatal(err)
		}
	})
	t.Logf("the memory grew by %.1f MiB over %d rounds", float64(grown)/mebibyte, calls)
	if grown > 32*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d rounds: the metadata or the schemas are not freed", float64(grown)/mebibyte, calls)
	}
}

// The metadata of a dictionary and of a file are freed as the others are.
func TestMetadataThatAreReadAreFreedWhenUnreachable(t *testing.T) {
	dictionary := testLoadedDictionary(t)
	file := fixtureFile(t, "metadata.json")
	const calls = 20000
	grown := growthWhileCollecting(t, calls, 500, func() {
		if _, err := dictionary.Metadata(); err != nil {
			t.Fatal(err)
		}
		if _, err := LoadMetadata(file); err != nil {
			t.Fatal(err)
		}
	})
	t.Logf("the memory grew by %.1f MiB over %d rounds", float64(grown)/mebibyte, calls)
	if grown > 32*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d rounds: the metadata are not freed", float64(grown)/mebibyte, calls)
	}
}

// A filter that is not closed is freed when it is no longer reachable.
func TestFiltersAreFreedWhenUnreachable(t *testing.T) {
	const calls = 3000
	grown := growthWhileCollecting(t, calls, 500, func() {
		if _, err := largeCharacterFilter(); err != nil {
			t.Fatal(err)
		}
		if _, err := largeTokenFilter(); err != nil {
			t.Fatal(err)
		}
	})
	t.Logf("the memory grew by %.1f MiB over %d rounds", float64(grown)/mebibyte, calls)
	if grown > 32*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d rounds: the filters are not freed", float64(grown)/mebibyte, calls)
	}
}

// A dictionary that is not closed is freed when it is no longer reachable.
func TestDictionariesAreFreedWhenUnreachable(t *testing.T) {
	files := contentsOf(t, builtDictionary(t))
	// A dictionary takes half a mebibyte: 300 MiB for all of them. What the
	// allocator of C keeps of those that were freed varies by some tens.
	const calls = 600
	grown := growthWhileCollecting(t, calls, 20, func() {
		if _, err := LoadDictionaryFromBytes(files); err != nil {
			t.Fatal(err)
		}
	})
	t.Logf("the memory grew by %.1f MiB over %d dictionaries", float64(grown)/mebibyte, calls)
	if grown > 128*mebibyte {
		t.Errorf("the memory grew by %.1f MiB over %d dictionaries: they are not freed", float64(grown)/mebibyte, calls)
	}
}
