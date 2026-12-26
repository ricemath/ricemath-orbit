\name{propagate_covariance_with_noise}
\alias{propagate_covariance_with_noise}
\alias{propagate_covariance_with_noise_f32}
\title{Gives the covariance of an orbit state after some time with process noise added}
\description{Gives the covariance of an orbit state after some time with process noise added. Use it for the prediction step of a filter.

The function \code{propagate_covariance_with_noise_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
propagate_covariance_with_noise(state, cov, noise, dt, mu)
propagate_covariance_with_noise_f32(state, cov, noise, dt, mu)
}
\arguments{
\item{state}{position in \code{L} and velocity in \code{L/t}; finite, position not zero.}
\item{cov}{6 by 6 covariance of the state; finite, symmetric, no negative diagonal.}
\item{noise}{6 by 6 process noise to add; finite, symmetric, no negative diagonal.}
\item{dt}{time step in \code{t}; finite, may be negative.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{The 6 by 6 covariance after \code{dt}, symmetric to the last bit.}
\section{Errors}{It fails when: An input breaks the limits above, or an entry is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
