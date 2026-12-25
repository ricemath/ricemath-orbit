\name{hill_drift_per_orbit}
\alias{hill_drift_per_orbit}
\alias{hill_drift_per_orbit_f32}
\title{Tells how far a chaser with a slightly different orbit size slips along the track in one orbit}
\description{Tells how far a chaser with a slightly different orbit size slips along the track in one orbit. Use it to size a coasting phase.

The function \code{hill_drift_per_orbit_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
hill_drift_per_orbit(da)
hill_drift_per_orbit_f32(da)
}
\arguments{
\item{da}{difference in semi-major axis in \code{L}; finite.}
}
\value{The along-track drift per orbit in \code{L}; negative means the chaser falls behind.}
\section{Errors}{It fails when: \code{da} is not finite, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
