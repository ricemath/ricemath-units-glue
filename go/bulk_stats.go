package unitsglue

import "math"

// ColumnStats holds the statistics of one result column of a bulk call. A failed row is
// counted in Failed and left out of the other fields. A field that does not exist (the mean
// of no row, the standard deviation of fewer than two rows, the extremes of no row) is NaN,
// and its row is 0.
type ColumnStats struct {
	Count, Failed  uint64
	Mean, StdDev   float64
	MinRow, MaxRow uint64
	Min, Max       float64
}

type extreme struct {
	row   uint64
	value float64
	set   bool
}

type summary struct {
	count, failed uint64
	mean, m2      float64
	min, max      extreme
}

// BulkStats is the running statistics of the result columns of a bulk call. The zero
// value of NewBulkStats(n) is ready; one value continues over the chunks of a file.
type BulkStats struct {
	cols []summary
}

// NewBulkStats makes empty statistics for a number of result columns.
func NewBulkStats(columns int) *BulkStats {
	if columns < 0 {
		columns = 0
	}
	return &BulkStats{cols: make([]summary, columns)}
}

// Columns returns the number of result columns.
func (s *BulkStats) Columns() int { return len(s.cols) }

// Column returns the named fields of one result column. It panics when i is out of range.
func (s *BulkStats) Column(i int) ColumnStats {
	c := s.cols[i]
	r := ColumnStats{Count: c.count, Failed: c.failed, Mean: math.NaN(), StdDev: math.NaN(), Min: math.NaN(), Max: math.NaN()}
	if c.count > 0 {
		r.Mean = c.mean
	}
	if c.count > 1 {
		r.StdDev = math.Sqrt(c.m2 / float64(c.count-1))
	}
	if c.min.set {
		r.MinRow, r.Min = c.min.row, c.min.value
	}
	if c.max.set {
		r.MaxRow, r.Max = c.max.row, c.max.value
	}
	return r
}

func (c *summary) push(row uint64, value float64) {
	if math.IsNaN(value) || math.IsInf(value, 0) {
		c.failed++
		return
	}
	c.count++
	d := value - c.mean
	c.mean += d / float64(c.count)
	c.m2 += float64(d * (value - c.mean))
	if !c.min.set || value < c.min.value {
		c.min = extreme{row, value, true}
	}
	if !c.max.set || value > c.max.value {
		c.max = extreme{row, value, true}
	}
}

func pick(a, b extreme, better func(x, y float64) bool) extreme {
	if !a.set {
		return b
	}
	if !b.set {
		return a
	}
	if better(b.value, a.value) || (!better(a.value, b.value) && b.row < a.row) {
		return b
	}
	return a
}

func (c *summary) merge(o *summary) {
	c.failed += o.failed
	c.min = pick(c.min, o.min, func(x, y float64) bool { return x < y })
	c.max = pick(c.max, o.max, func(x, y float64) bool { return x > y })
	if o.count == 0 {
		return
	}
	if c.count == 0 {
		c.count, c.mean, c.m2 = o.count, o.mean, o.m2
		return
	}
	n := c.count + o.count
	na, nb, nt := float64(c.count), float64(o.count), float64(n)
	d := o.mean - c.mean
	c.mean += float64(d * (nb / nt))
	c.m2 += o.m2 + float64(float64(d*d)*(float64(na*nb)/nt))
	c.count = n
}

// MergeBulkStats returns the statistics of the joined input of a and b (for example the
// parts of two goroutines). It returns nil when the column counts differ. The arguments do
// not change.
func MergeBulkStats(a, b *BulkStats) *BulkStats {
	if len(a.cols) != len(b.cols) {
		return nil
	}
	r := &BulkStats{cols: append([]summary(nil), a.cols...)}
	for i := range r.cols {
		r.cols[i].merge(&b.cols[i])
	}
	return r
}

// CallBatchStats runs CallBatch and fills statistics of the results in the same pass. The
// present function CallBatch does not change. firstRow is the number of the first row of this
// call in the whole file; the same stats value continues over chunks. A bad row is counted
// and left out of the mean and the extremes. stats must have one column for each output;
// otherwise the code is -7 and nothing is written. The other codes are those of CallBatch.
func CallBatchStats(function uint32, inputs, outputs [][]float64, status []int32, stats *BulkStats, firstRow uint64) error {
	known := int(function) < len(BulkFunctions()) && len(outputs) == len(BulkFunctions()[function].Outputs)
	if known && (stats == nil || len(stats.cols) != len(outputs)) {
		return &BulkError{-7, "the statistics have a wrong column count"}
	}
	if err := CallBatch(function, inputs, outputs, status); err != nil {
		return err
	}
	for k, col := range outputs {
		sum := &stats.cols[k]
		for i, code := range status {
			if code == StatusOK {
				sum.push(firstRow+uint64(i), col[i])
			} else {
				sum.failed++
			}
		}
	}
	return nil
}
