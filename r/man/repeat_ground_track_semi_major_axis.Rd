\name{repeat_ground_track_semi_major_axis}
\alias{repeat_ground_track_semi_major_axis}
\alias{repeat_ground_track_semi_major_axis_f32}
\title{Gives the size of a circular orbit whose ground track repeats}
\description{Gives the size of a circular orbit whose ground track repeats. Use it to choose a height for a survey mission.

The function \code{repeat_ground_track_semi_major_axis_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
repeat_ground_track_semi_major_axis(revs, days, omega, mu)
repeat_ground_track_semi_major_axis_f32(revs, days, omega, mu)
}
\arguments{
\item{revs}{orbits in one repeat cycle; integer in \code{[1, 4294967295]}.}
\item{days}{planet turns in one repeat cycle; integer in \code{[1, 4294967295]}.}
\item{omega}{rotation rate of the planet in rad/s; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{The semi-major axis in \code{L}.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
