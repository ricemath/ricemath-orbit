\name{j2_rates}
\alias{j2_rates}
\alias{j2_rates_f32}
\title{Estimates how a planet's bulge slowly turns an oval orbit and changes its timing}
\description{Estimates how a planet's bulge slowly turns an oval orbit and changes its timing. Use it to estimate average changes rather than changes within one orbit.

The function \code{j2_rates_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
j2_rates(a, e, i, mu, j2, r_eq)
j2_rates_f32(a, e, i, mu, j2, r_eq)
}
\arguments{
\item{a}{semi-major axis in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
\item{i}{inclination in rad; finite in \code{[0, pi]} with mathematical pi as the upper bound.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{j2}{dimensionless bulge coefficient; any finite value, including zero and either sign.}
\item{r_eq}{equatorial radius of the central body in \code{L}; finite and greater than zero.}
}
\value{\code{J2Rates.raan_dot}, \code{argp_dot}, and \code{mean_anomaly_dot} in \code{rad/t}; the last includes ordinary mean motion.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
