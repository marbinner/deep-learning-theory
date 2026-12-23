---
type: paper
title: "Fast Numerical Approximation of Parabolic Problems Using Model Order Reduction and the Laplace Transform"
authors: [Fernando Henríquez, Jan S. Hesthaven]
year: 2026
venue: "Mathematical Models and Methods in Applied Sciences 36, 1877–1933"
arxiv: "2403.02847"
doi: "10.1142/s0218202526500284"
summary: "Proves that the solution of a discretized linear heat equation stays near a space of few dimensions, with an error that falls exponentially in the dimension at a rate that depends on the discretization."
review: draft
---

## What it shows

The paper treats linear parabolic equations, such as the heat equation, on a bounded domain, with coefficients that do not depend on time. A discretization in space turns the equation into a large linear system of differential equations. The authors replace this system by a small one: they choose a linear space of $r$ dimensions and solve the equation inside it. The space comes from solutions of the Laplace-transformed equation at a few complex frequencies, so that no step through time is needed to find it.

- **The two best spaces agree.** Measure the error of a space by the integral over all times of the squared distance to it, with the weight $\exp(-2\alpha\tau)$. The space that is best in this sense is also best for the Laplace transform on the line where the real part of the frequency is $\alpha$ (Eqs. 4.20 and 4.21). This follows from the Paley–Wiener theorem (Theorem 4.1).
- **The error falls exponentially.** Let $u$ be the solution of the large system and $v$ that of the small one, in the best space of $r$ dimensions. For every $\alpha>\alpha_0$ there is a number larger than one such that, for every $\varrho$ between one and this number,

$$\Bigl(\int_0^\infty\exp(-2\alpha\tau)\,\lVert u(\tau)-v(\tau)\rVert^2\,\mathrm{d}\tau\Bigr)^{1/2}\le A\,\varrho^{-r}+A_0$$

for every $r$ up to the dimension of the large system (Theorem 4.5). Here $A$ depends on the source, the start, $\alpha$, $\varrho$ and the discretization, and $A_0$ is a multiple of the distance of the start from the small space.
- **Where the rate comes from.** The proof maps the half plane of frequencies to a disc. In the new variable the transform extends analytically to a larger disc, and the first coefficients of its Taylor series span a good space (Lemma 4.6).
- **Computed spaces.** The exponential bound remains when the space is computed from finitely many frequencies, with a further error that falls exponentially in their number (Theorem 5.1). In an example on the unit square with 39601 unknowns, the figures go up to about 15 dimensions (Section 6.3).

The conditions of Theorem 4.5 are in Assumption 4.4. The source and its derivative in time are square integrable with the weight $\exp(-2\alpha_0\tau)$, where $\alpha_0>0$. The Laplace transform of this derivative extends analytically to the complement of an open set on the left of the line with real part $\alpha_0$. The start and the coefficients of the equation are smooth enough.

> [!notation]
> - $\tau$ — the time in the equation.
> - $r$ — the dimension of the small space, `R` in the paper.
> - $u$ — the solution of the large system, a function of $\tau$ with values in a space of functions on the domain.
> - $v$ — the solution of the small system.
> - $\alpha$ — the rate of the weight in time.
> - $\alpha_0$ — the rate for which the data of the equation are assumed to be integrable.
> - $\varrho$ — the factor by which the bound falls with each dimension, `η` in the paper.
> - $A$ — the constant of the bound.
> - $A_0$ — the part of the bound that comes from the start. It changes with $r$.

The norm $\lVert\cdot\rVert$ is the one of the Sobolev space $H^1_0$, which measures the gradient in space.

## Limits

- **The constants depend on the discretization.** The paper writes the bound up to a factor that does not. But $A$ and $A_0$ also contain the constant of an inverse inequality, which is expected to grow without bound as the mesh is refined (Remark 4.4). $A$ also contains the smallest and the largest eigenvalue of the discrete operator (Eq. 4.13).
- **The rate depends on it too.** In general the largest possible $\varrho$ tends to one as the mesh is refined (Remark 4.6). So the theorem gives no dimension that is enough for all meshes.
- The error is an average over time with a weight that makes late times count less. The theorem does not bound the error at every single time.
- The term $A_0$ does not fall exponentially in the statement. Remark 4.5 removes it by applying the method to the difference between the solution and its start.
- The equation is linear and its operator does not change in time. The function that is extended to complex values is the Laplace transform, in the frequency. The paper does not extend the solution to complex times.
- The theorem is an upper bound. The paper does not treat neural networks or training.

This note describes the third arXiv version, of January 2026. The published paper was not compared with it.
