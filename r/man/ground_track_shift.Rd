\name{ground_track_shift}
\alias{ground_track_shift}
\alias{ground_track_shift_f32}
\title{Gives how far west the ground track moves in one orbit}
\description{Gives how far west the ground track moves in one orbit. Use it to see how passes line up.

The function \code{ground_track_shift_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
ground_track_shift(period, omega)
ground_track_shift_f32(period, omega)
}
\arguments{
\item{period}{orbit period in s; finite and greater than zero.}
\item{omega}{rotation rate of the planet in rad/s; finite.}
}
\value{The shift in rad; west is negative.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
