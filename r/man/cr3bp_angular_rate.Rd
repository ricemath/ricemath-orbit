\name{cr3bp_angular_rate}
\alias{cr3bp_angular_rate}
\alias{cr3bp_angular_rate_f32}
\title{Gives the angular rate of two bodies on a circular orbit around each other}
\description{Gives the angular rate of two bodies on a circular orbit around each other. Use it to change between three-body units and seconds.

The function \code{cr3bp_angular_rate_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cr3bp_angular_rate(mu_total, a)
cr3bp_angular_rate_f32(mu_total, a)
}
\arguments{
\item{mu_total}{summed gravity strength in \code{m^3/s^2}; finite and greater than zero.}
\item{a}{distance between the bodies in m; finite and greater than zero.}
}
\value{The angular rate in rad/s.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
