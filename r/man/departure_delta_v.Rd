\name{departure_delta_v}
\alias{departure_delta_v}
\alias{departure_delta_v_f32}
\title{Tells you the speed increase needed to leave a circular orbit with a chosen escape speed}
\description{Tells you the speed increase needed to leave a circular orbit with a chosen escape speed. Use it to estimate a departure burn.

The function \code{departure_delta_v_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
departure_delta_v(r, v_inf, mu)
departure_delta_v_f32(r, v_inf, mu)
}
\arguments{
\item{r}{starting circular radius in \code{L}; finite and greater than zero.}
\item{v_inf}{speed remaining far from the central body in \code{L/t}; finite and at least zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Departure delta-v magnitude in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
