\name{eccentric_longitude_from_mean}
\alias{eccentric_longitude_from_mean}
\alias{eccentric_longitude_from_mean_f32}
\title{Finds the helper-circle longitude from a mean longitude}
\description{Finds the helper-circle longitude from a mean longitude. Use it as an intermediate step in an equinoctial position calculation.

The function \code{eccentric_longitude_from_mean_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
eccentric_longitude_from_mean(f, g, mean_longitude)
eccentric_longitude_from_mean_f32(f, g, mean_longitude)
}
\arguments{
\item{f}{See the function page of the library.}
\item{g}{See the function page of the library.}
\item{mean_longitude}{mean longitude in rad; any finite value.}
}
\value{Eccentric longitude in \code{[0, 2 pi)} rad.}
\section{Errors}{It fails when: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
