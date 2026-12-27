package lindera

// #include "lindera.h"
import "C"

import "unsafe"

// Token is a token of a text. A tokenizer gives the tokens of a text, and a
// program can make one for [TokenFilter.Apply].
//
// Its strings are parts of one copy of the bytes of the result they came
// from, so a string that is kept keeps the bytes of the whole text alive.
// strings.Clone makes a string that stands alone.
type Token struct {
	// Surface is the surface form: the text of the token.
	Surface string
	// ByteStart is where the token starts in the text that was tokenized,
	// in bytes.
	ByteStart int
	// ByteEnd is where the token ends in that text (exclusive), in bytes.
	ByteEnd int
	// Position is the position of the token among the tokens, from 0.
	Position int
	// PositionLength is the number of positions the token spans: 1, or
	// more for a token that a token filter made of several. The tokens
	// the package gives have at least 1; in a token a program makes, 0
	// is taken as 1.
	PositionLength int
	// Details are the fields of the word in the dictionary: the part of
	// speech, the reading and so on.
	Details []string
	// WordID is the ID of the word in the dictionary.
	WordID uint32
	// Unknown reports whether the word is not in the dictionary.
	Unknown bool
	// Dependency is the bunsetsu of the token and what it depends on, or
	// nil unless the token filter japanese_dependency wrote it.
	Dependency *Dependency
}

// SurfaceToken is a token without its details: its surface form and where
// it is in the text. [Tokenizer.TokenizeSurfaces] gives them.
//
// Its string is a part of a copy of the bytes of the result, as the strings
// of a [Token] are.
type SurfaceToken struct {
	// Surface is the surface form: the text of the token.
	Surface string
	// ByteStart is where the token starts in the text that was tokenized,
	// in bytes.
	ByteStart int
	// ByteEnd is where the token ends in that text (exclusive), in bytes.
	ByteEnd int
}

// NBestResult is one of the N best tokenizations of a text.
// [Tokenizer.TokenizeNBest] gives them, the best first.
type NBestResult struct {
	// Tokens are the tokens of this tokenization.
	Tokens []Token
	// Cost is its cost: the lower, the better.
	Cost int64
}

// NoHead is the Head of the last bunsetsu of a sentence, which depends on no
// other.
const NoHead = -1

// Dependency is the bunsetsu of a token and what that bunsetsu depends on,
// which the token filter japanese_dependency writes.
type Dependency struct {
	// Score is the score of the decision that attached the bunsetsu to its
	// head.
	Score float64
	// Sentence is the number of the sentence in the text, from 0.
	Sentence int
	// Bunsetsu is the number of the bunsetsu of the token in its sentence,
	// from 0.
	Bunsetsu int
	// Head is the number of the bunsetsu that one depends on, or NoHead.
	Head int
	// Role is what the token is in its bunsetsu.
	Role BunsetsuRole
}

// BunsetsuRole is what a token is in its bunsetsu.
type BunsetsuRole uint32

// The roles of a token in its bunsetsu.
const (
	// RoleHead is the head: the content word the bunsetsu is about.
	RoleHead BunsetsuRole = C.LINDERA_BUNSETSU_ROLE_HEAD
	// RoleFunction is the function word that says how the bunsetsu
	// relates to its head.
	RoleFunction BunsetsuRole = C.LINDERA_BUNSETSU_ROLE_FUNCTION
	// RoleHeadFunction is a token that is both.
	RoleHeadFunction BunsetsuRole = C.LINDERA_BUNSETSU_ROLE_HEAD_FUNCTION
	// RoleOther is any other token.
	RoleOther BunsetsuRole = C.LINDERA_BUNSETSU_ROLE_OTHER
)

// String returns the name the library gives the role, such as "head".
func (r BunsetsuRole) String() string {
	return C.GoString(C.lindera_bunsetsu_role_name(C.LinderaBunsetsuRole(r)))
}

// block is one copy of the bytes the strings of a list of a result point
// into: each string of the list becomes a part of it.
type block struct {
	// text is the copy.
	text string
	// first is the address, in the result, of the first byte of the copy.
	first uintptr
}

// blockRange finds the bytes the strings of a list point into: it is given
// every string of the list, and then the block that was read from the
// result is copied once.
type blockRange struct {
	// base and limit are the block of the whole result, which no string
	// may leave.
	base, limit uintptr
	// lo and hi are the bytes the strings seen so far cover.
	lo, hi uintptr
}

// newBlockRange starts a range in the block of a result.
func newBlockRange(arena C.LinderaStr) blockRange {
	base := uintptr(unsafe.Pointer(arena.ptr))
	limit := base + uintptr(arena.len)
	return blockRange{base: base, limit: limit, lo: limit, hi: base}
}

// add makes the range cover a string. It reports whether the string is
// inside the block of the result.
func (r *blockRange) add(s C.LinderaStr) bool {
	if s.len == 0 {
		return true
	}
	start := uintptr(unsafe.Pointer(s.ptr))
	end := start + uintptr(s.len)
	if start < r.base || end > r.limit || end < start {
		return false
	}
	r.lo = min(r.lo, start)
	r.hi = max(r.hi, end)
	return true
}

// copy copies the bytes of the range out of the result.
func (r *blockRange) copy(arena C.LinderaStr) block {
	if r.hi <= r.lo {
		return block{}
	}
	first := unsafe.Add(unsafe.Pointer(arena.ptr), r.lo-r.base)
	return block{text: string(unsafe.Slice((*byte)(first), r.hi-r.lo)), first: r.lo}
}

// part returns the string of the copy that a string of the result is.
func (b block) part(s C.LinderaStr) string {
	if s.len == 0 {
		return ""
	}
	start := uintptr(unsafe.Pointer(s.ptr)) - b.first
	return b.text[start : start+uintptr(s.len)]
}

// errOutsideBlock is the error of a result whose strings are not in its
// block: the library does not give one.
func errOutsideBlock() error {
	return &Error{Kind: KindRuntime, Message: "a string of the result is outside the block of its bytes"}
}

// tokensOf copies a list of tokens of a result into Go values. The bytes of
// the list are copied once, the details of all tokens are one slice, and so
// are their dependencies: the number of allocations does not grow with the
// number of tokens. It is called before the result is freed.
func tokensOf(list C.LinderaTokens) ([]Token, error) {
	n := int(list.len)
	if n == 0 {
		return nil, nil
	}
	source := unsafe.Slice(list.tokens, n)

	bytes := newBlockRange(list.arena)
	details, dependencies := 0, 0
	for i := range source {
		c := &source[i]
		if !bytes.add(c.surface) {
			return nil, errOutsideBlock()
		}
		for _, detail := range unsafe.Slice(c.details, int(c.details_len)) {
			if !bytes.add(detail) {
				return nil, errOutsideBlock()
			}
		}
		details += int(c.details_len)
		if c.dependency != nil {
			dependencies++
		}
	}
	copied := bytes.copy(list.arena)

	tokens := make([]Token, n)
	allDetails := make([]string, details)
	var allDependencies []Dependency
	if dependencies > 0 {
		allDependencies = make([]Dependency, 0, dependencies)
	}
	next := 0
	for i := range source {
		c := &source[i]
		count := int(c.details_len)
		// The capacity ends with the details of the token, so that an
		// append to them does not write into those of the next token.
		own := allDetails[next : next+count : next+count]
		for j, detail := range unsafe.Slice(c.details, count) {
			own[j] = copied.part(detail)
		}
		next += count
		tokens[i] = Token{
			Surface:        copied.part(c.surface),
			ByteStart:      int(c.byte_start),
			ByteEnd:        int(c.byte_end),
			Position:       int(c.position),
			PositionLength: int(c.position_length),
			Details:        own,
			WordID:         uint32(c.word_id),
			Unknown:        c.flags&C.LINDERA_TOKEN_FLAG_UNKNOWN != 0,
		}
		if c.dependency != nil {
			allDependencies = append(allDependencies, dependencyOf(c.dependency))
			tokens[i].Dependency = &allDependencies[len(allDependencies)-1]
		}
	}
	return tokens, nil
}

// surfacesOf copies a list of surfaces of a result into Go values, with one
// copy of the bytes of the list. It is called before the result is freed.
func surfacesOf(list C.LinderaSurfaces) ([]SurfaceToken, error) {
	n := int(list.len)
	if n == 0 {
		return nil, nil
	}
	source := unsafe.Slice(list.surfaces, n)

	bytes := newBlockRange(list.arena)
	for i := range source {
		if !bytes.add(source[i].surface) {
			return nil, errOutsideBlock()
		}
	}
	copied := bytes.copy(list.arena)

	surfaces := make([]SurfaceToken, n)
	for i := range source {
		c := &source[i]
		surfaces[i] = SurfaceToken{
			Surface:   copied.part(c.surface),
			ByteStart: int(c.byte_start),
			ByteEnd:   int(c.byte_end),
		}
	}
	return surfaces, nil
}

// nbestOf copies the N best tokenizations of a text into Go values: the
// bytes of each tokenization are copied once, so a string of one does not
// keep the bytes of the others alive. It is called before the result is
// freed.
func nbestOf(list C.LinderaNbest) ([]NBestResult, error) {
	n := int(list.len)
	if n == 0 {
		return nil, nil
	}
	source := unsafe.Slice(list.results, n)
	results := make([]NBestResult, n)
	for i := range source {
		tokens, err := tokensOf(source[i].tokens)
		if err != nil {
			return nil, err
		}
		results[i] = NBestResult{Tokens: tokens, Cost: int64(source[i].cost)}
	}
	return results, nil
}

// dependencyOf copies the dependency of a token.
func dependencyOf(c *C.LinderaTokenDependency) Dependency {
	head := NoHead
	if c.head != C.LINDERA_NO_HEAD {
		head = int(c.head)
	}
	return Dependency{
		Score:    float64(c.score),
		Sentence: int(c.sentence),
		Bunsetsu: int(c.bunsetsu),
		Head:     head,
		Role:     BunsetsuRole(c.role),
	}
}
