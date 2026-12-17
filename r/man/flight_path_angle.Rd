\name{flight_path_angle}
\alias{flight_path_angle}
\alias{flight_path_angle_f32}
\title{Tells you how steeply a body moves toward or away from the central body}
\description{Tells you how steeply a body moves toward or away from the central body. Use it to compare the motion direction with a direction across the radius.

The function \code{flight_path_angle_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
flight_path_angle(e, nu)
flight_path_angle_f32(e, nu)
}
\arguments{
\item{e}{dimensionless eccentricity; finite and at least zero.}
\item{nu}{true anomaly in rad; any finite value.}
}
\value{Flight-path angle in rad; positive for motion away from the centre.}
\section{Errors}{It fails when: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
