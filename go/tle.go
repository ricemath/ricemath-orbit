package orbit

import (
	"strconv"
	"strings"
)

// Tle holds TLE fields in file units: degrees, rev/day, and inverse Earth radii.
// Ndot and Nddot retain the file's division by two and six respectively.
type Tle struct {
	Satnum                                                               uint32
	Classification                                                       byte
	Designator                                                           string
	EpochYear                                                            uint32
	EpochDay, Ndot, Nddot, Bstar                                         float64
	EphemerisType                                                        byte
	ElementNumber                                                        uint32
	Inclination, Raan, Eccentricity, ArgPerigee, MeanAnomaly, MeanMotion float64
	RevNumber                                                            uint32
}

// TleChecksum sums digits and minus signs modulo ten; exclude the stored digit.
// Other UTF-8 bytes count zero, as in the Rust function.
func TleChecksum(line string) uint8 {
	sum := uint8(0)
	for i := range len(line) {
		b := line[i]
		if b >= '0' && b <= '9' {
			sum = (sum + b - '0') % 10
		} else if b == '-' {
			sum = (sum + 1) % 10
		}
	}
	return sum
}

type tleReader struct{ err error }

func (p *tleReader) fail(name, reason string) {
	if p.err == nil {
		p.err = &InvalidInputError{Name: name, Reason: reason}
	}
}

func (p *tleReader) blank(s string, i int, name string) {
	if s[i] != ' ' {
		p.fail(name, "must be a blank")
	}
}

func (p *tleReader) digits(s, name string) uint32 {
	body := strings.TrimLeft(s, " ")
	if body == "" {
		p.fail(name, "must not be empty")
		return 0
	}
	for i := range len(body) {
		if body[i] < '0' || body[i] > '9' {
			p.fail(name, "must be decimal digits")
			return 0
		}
	}
	v, err := strconv.ParseUint(body, 10, 32)
	if err != nil {
		p.fail(name, "must be decimal digits")
	}
	return uint32(v)
}

func (p *tleReader) decimal(s, name string) float64 {
	s = strings.TrimSpace(s)
	body := strings.TrimLeft(s, "+-")
	for i := range len(body) {
		if (body[i] < '0' || body[i] > '9') && body[i] != '.' {
			p.fail(name, "must be a decimal number")
			return 0
		}
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		p.fail(name, "must be a decimal number")
	}
	return v
}

func (p *tleReader) implied(s, name string) float64 {
	valid := (s[0] == ' ' || s[0] == '+' || s[0] == '-') && (s[6] == ' ' || s[6] == '+' || s[6] == '-') && s[7] >= '0' && s[7] <= '9'
	for i := 1; i <= 5; i++ {
		valid = valid && s[i] >= '0' && s[i] <= '9'
	}
	if !valid {
		p.fail(name, "must be sign, 5 digits, exponent sign and digit")
		return 0
	}
	sign, exp := "+", "+"
	if s[0] == '-' {
		sign = "-"
	}
	if s[6] == '-' {
		exp = "-"
	}
	v, err := strconv.ParseFloat(sign+"0."+s[1:6]+"e"+exp+s[7:], 64)
	if err != nil {
		p.fail(name, "must be sign, 5 digits, exponent sign and digit")
	}
	return v
}

func (p *tleReader) bounded(v, lo, hi float64, open bool, name string) float64 {
	if !(v >= lo && (v < hi || (!open && v <= hi))) {
		p.fail(name, "is outside its range")
	}
	return v
}

func (p *tleReader) line(s string, number byte, name string) {
	if len(s) != 69 {
		p.fail(name, "must be 69 ASCII characters")
		return
	}
	for i := range len(s) {
		if s[i] > 127 {
			p.fail(name, "must be 69 ASCII characters")
			return
		}
	}
	if s[0] != number || s[1] != ' ' {
		p.fail(name, "must start with its line number and a blank")
		return
	}
	if s[68] < '0' || s[68] > '9' || s[68]-'0' != TleChecksum(s[:68]) {
		p.fail(name+".checksum", "does not match the digits of the line")
	}
}

// ParseTle parses 69 ASCII characters per line, removing trailing CR and LF.
// It returns InvalidInputError for the first bad field, in Rust check order.
// The year cutoff is 57; epoch days are in [1,367). This does not propagate a satellite.
func ParseTle(line1, line2 string) (Tle, error) {
	a, b := strings.TrimRight(line1, "\r\n"), strings.TrimRight(line2, "\r\n")
	p := tleReader{}
	p.line(a, '1', "line1")
	p.line(b, '2', "line2")
	if p.err != nil {
		return Tle{}, p.err
	}
	t := Tle{}
	t.Satnum = p.digits(a[2:7], "satnum")
	t.Classification = a[7]
	lower := a[7] >= 'a' && a[7] <= 'z'
	upper := a[7] >= 'A' && a[7] <= 'Z'
	if !lower && !upper {
		p.fail("classification", "must be a letter")
	}
	p.blank(a, 8, "line1")
	t.Designator = a[9:17]
	p.blank(a, 17, "line1")
	yy := p.digits(a[18:20], "epoch_year")
	t.EpochYear = 1900 + yy
	if yy < 57 {
		t.EpochYear = 2000 + yy
	}
	t.EpochDay = p.bounded(p.decimal(a[20:32], "epoch_day"), 1, 367, true, "epoch_day")
	p.blank(a, 32, "line1")
	t.Ndot = p.decimal(a[33:43], "ndot")
	p.blank(a, 43, "line1")
	t.Nddot = p.implied(a[44:52], "nddot")
	p.blank(a, 52, "line1")
	t.Bstar = p.implied(a[53:61], "bstar")
	p.blank(a, 61, "line1")
	if a[62] < '0' || a[62] > '9' {
		p.fail("ephemeris_type", "must be a digit")
	}
	t.EphemerisType = a[62] - '0'
	p.blank(a, 63, "line1")
	t.ElementNumber = p.digits(a[64:68], "element_number")
	p.readLine2(b, &t)
	if p.err != nil {
		return Tle{}, p.err
	}
	return t, nil
}

func (p *tleReader) readLine2(b string, t *Tle) {
	if p.digits(b[2:7], "line2.satnum") != t.Satnum {
		p.fail("line2.satnum", "must equal the number of line 1")
	}
	p.blank(b, 7, "line2")
	t.Inclination = p.bounded(p.decimal(b[8:16], "inclination"), 0, 180, false, "inclination")
	p.blank(b, 16, "line2")
	t.Raan = p.bounded(p.decimal(b[17:25], "raan"), 0, 360, true, "raan")
	p.blank(b, 25, "line2")
	for i := 26; i < 33; i++ {
		if b[i] < '0' || b[i] > '9' {
			p.fail("eccentricity", "must be 7 digits")
		}
	}
	t.Eccentricity = p.decimal("0."+b[26:33], "eccentricity")
	p.blank(b, 33, "line2")
	t.ArgPerigee = p.bounded(p.decimal(b[34:42], "arg_perigee"), 0, 360, true, "arg_perigee")
	p.blank(b, 42, "line2")
	t.MeanAnomaly = p.bounded(p.decimal(b[43:51], "mean_anomaly"), 0, 360, true, "mean_anomaly")
	p.blank(b, 51, "line2")
	t.MeanMotion = p.decimal(b[52:63], "mean_motion")
	if t.MeanMotion <= 0 {
		p.fail("mean_motion", "must be greater than 0")
	}
	t.RevNumber = p.digits(b[63:68], "rev_number")
}
