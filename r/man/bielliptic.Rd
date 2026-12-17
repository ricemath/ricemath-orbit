\name{bielliptic}
\alias{bielliptic}
\alias{bielliptic_f32}
\title{Tells you the three velocity changes and travel time for a change through an intermediate high point}
\description{Tells you the three velocity changes and travel time for a change through an intermediate high point. Use it to compare this route with a direct two-burn transfer.

The function \code{bielliptic_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
bielliptic(r1, rb, r2, mu)
bielliptic_f32(r1, rb, r2, mu)
}
\arguments{
\item{r1}{starting circular radius in \code{L}; finite and greater than zero.}
\item{rb}{intermediate apoapsis radius in \code{L}; finite and greater than zero. It must be at least both \code{r1} and \code{r2}.}
\item{r2}{ending circular radius in \code{L}; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{\code{BiElliptic.dv1}, \code{dv2}, \code{dv3} in \code{L/t} and \code{tof} in \code{t}; \code{dv1} is outward, \code{dv2} follows the radius change, and \code{dv3} is braking.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
