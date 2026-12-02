package unitsglue

import (
	"errors"
	"fmt"
)

var (
	// ErrInvalidInput identifies an invalid argument.
	ErrInvalidInput = errors.New("InvalidInput")
	// ErrSyntax identifies invalid unit text.
	ErrSyntax = errors.New("Syntax")
	// ErrUnknownUnit identifies an unknown unit symbol.
	ErrUnknownUnit = errors.New("UnknownUnit")
	// ErrPrefixNotAllowed identifies a prefix on a unit that forbids it.
	ErrPrefixNotAllowed = errors.New("PrefixNotAllowed")
	// ErrAffineInCompound identifies an absolute temperature in a compound expression.
	ErrAffineInCompound = errors.New("AffineInCompound")
	// ErrDimensionMismatch identifies different source and target dimensions.
	ErrDimensionMismatch = errors.New("DimensionMismatch")
	// ErrNoValue identifies a result that cannot be represented.
	ErrNoValue = errors.New("NoValue")
)

// InvalidInputError reports an invalid argument.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// SyntaxError reports invalid unit text.
type SyntaxError struct {
	Position int
	Reason   string
}

func (e *SyntaxError) Error() string {
	return fmt.Sprintf("syntax error at byte %d: %s", e.Position, e.Reason)
}

// Is reports whether target is ErrSyntax.
func (e *SyntaxError) Is(target error) bool { return target == ErrSyntax }

// UnknownUnitError reports an unknown unit symbol.
type UnknownUnitError struct{ Position int }

func (e *UnknownUnitError) Error() string { return fmt.Sprintf("unknown unit at byte %d", e.Position) }

// Is reports whether target is ErrUnknownUnit.
func (e *UnknownUnitError) Is(target error) bool { return target == ErrUnknownUnit }

// PrefixNotAllowedError reports a prefix on a unit that forbids it.
type PrefixNotAllowedError struct{ Position int }

func (e *PrefixNotAllowedError) Error() string {
	return fmt.Sprintf("the unit at byte %d takes no prefix", e.Position)
}

// Is reports whether target is ErrPrefixNotAllowed.
func (e *PrefixNotAllowedError) Is(target error) bool { return target == ErrPrefixNotAllowed }

// AffineInCompoundError reports an absolute temperature in a compound expression.
type AffineInCompoundError struct{ Position int }

func (e *AffineInCompoundError) Error() string {
	return fmt.Sprintf("the affine unit at byte %d is in a compound expression (use delta_degC or delta_degF)", e.Position)
}

// Is reports whether target is ErrAffineInCompound.
func (e *AffineInCompoundError) Is(target error) bool { return target == ErrAffineInCompound }

// DimensionMismatchError reports different source and target dimensions.
type DimensionMismatchError struct{ From, To string }

func (e *DimensionMismatchError) Error() string {
	return fmt.Sprintf("dimension mismatch: %s and %s", e.From, e.To)
}

// Is reports whether target is ErrDimensionMismatch.
func (e *DimensionMismatchError) Is(target error) bool { return target == ErrDimensionMismatch }

// NoValueError reports a result that cannot be represented.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return fmt.Sprintf("no value: %s", e.Reason) }

// Is reports whether target is ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }
