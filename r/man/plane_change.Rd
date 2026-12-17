\name{plane_change}
\alias{plane_change}
\alias{plane_change_f32}
\title{Tells you the velocity change needed to turn the direction of motion without a speed change}
\description{Tells you the velocity change needed to turn the direction of motion without a speed change. Use it to estimate the cost of a change of orbit plane.

The function \code{plane_change_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
plane_change(v, angle)
plane_change_f32(v, angle)
}
\arguments{
\item{v}{speed before and after the turn in \code{L/t}; finite and at least zero.}
\item{angle}{angle between the old and new velocity directions in rad; finite in \code{[0, pi]}.}
}
\value{Nonnegative delta-v magnitude in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
