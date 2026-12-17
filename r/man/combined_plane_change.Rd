\name{combined_plane_change}
\alias{combined_plane_change}
\alias{combined_plane_change_f32}
\title{Tells you the velocity change needed to turn and change speed in one burn}
\description{Tells you the velocity change needed to turn and change speed in one burn. Use it to compare one combined burn with separate burns.

The function \code{combined_plane_change_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
combined_plane_change(v1, v2, angle)
combined_plane_change_f32(v1, v2, angle)
}
\arguments{
\item{v1}{speed before the burn in \code{L/t}; finite and at least zero.}
\item{v2}{speed after the burn in \code{L/t}; finite and at least zero.}
\item{angle}{angle between the old and new velocity directions in rad; finite in \code{[0, pi]}.}
}
\value{Nonnegative delta-v magnitude in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
