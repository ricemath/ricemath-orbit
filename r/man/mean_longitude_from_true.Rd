\name{mean_longitude_from_true}
\alias{mean_longitude_from_true}
\alias{mean_longitude_from_true_f32}
\title{Turns a current path direction into a mean longitude}
\description{Turns a current path direction into a mean longitude. Use it to connect an equinoctial position to time.

The function \code{mean_longitude_from_true_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
mean_longitude_from_true(f, g, true_longitude)
mean_longitude_from_true_f32(f, g, true_longitude)
}
\arguments{
\item{f}{See the function page of the library.}
\item{g}{See the function page of the library.}
\item{true_longitude}{true longitude in rad; any finite value.}
}
\value{Mean longitude in \code{[0, 2 pi)} rad.}
\section{Errors}{It fails when: A shape coordinate or longitude is not finite, or the shape is not elliptic. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
