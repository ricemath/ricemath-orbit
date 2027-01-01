\name{parse_tle}
\alias{parse_tle}
\alias{tle_checksum}
\alias{sgp4_init}
\title{Read Two-Line Elements and Initialize a Near-Earth Model}
\description{Call the C library to check or read TLE text and initialize SGP4.}
\usage{
tle_checksum(line)
parse_tle(line1, line2)
sgp4_init(tle, gravity = 0)
}
\arguments{
\item{line}{One ASCII string. Use the first 68 characters for a TLE check digit.}
\item{line1, line2}{The two complete 69-character TLE lines, including check digits.}
\item{tle}{A named list as returned by \code{parse_tle}.}
\item{gravity}{0 for WGS-72 or 1 for WGS-84.}
}
\value{The checksum is an integer from 0 to 9. The parser returns a named list
with numeric fields and text classification and eight-byte designator fields.
Angles are in degrees; mean motion is in revolutions per day.
The initializer returns a managed external pointer of class \code{orbit_sgp4}.
Use it only in the R session that created it. The R package does not expose model propagation.}
\details{Invalid native inputs raise \code{ricemath_orbit_error}, including its
field and reason. Invalid R types or integer ranges raise ordinary R errors.
Only recovered periods below 225 minutes are supported.}
