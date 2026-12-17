\name{true_longitude_from_mean}
\alias{true_longitude_from_mean}
\alias{true_longitude_from_mean_f32}
\title{Finds the current path direction from a mean longitude}
\description{Finds the current path direction from a mean longitude. Use it to recover position in an equinoctial orbit calculation.

The function \code{true_longitude_from_mean_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
true_longitude_from_mean(f, g, mean_longitude)
true_longitude_from_mean_f32(f, g, mean_longitude)
}
\arguments{
\item{f}{See the function page of the library.}
\item{g}{See the function page of the library.}
\item{mean_longitude}{mean longitude in rad; any finite value.}
}
\value{True longitude in \code{[0, 2 pi)} rad.}
\section{Errors}{It fails when: A shape coordinate or longitude is not finite, the shape is not elliptic, or the equation search reaches its 100-step limit. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
