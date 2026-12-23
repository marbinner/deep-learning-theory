---
type: assumption
aliases: [Typical activations]
summary: "The statement holds for almost every choice of the coefficients when a polynomial of high enough degree is added to the activation, whatever the activation was."
axis: architecture
review: draft
---

A statement holds for a **typical activation** if there is a degree $r_0$, which may depend on the shapes of the networks and the numbers of examples in the statement, with the following property. For every function $\varphi_0:\mathbb{R}\to\mathbb{R}$ with derivatives of all orders and every $r\ge r_0$, the statement holds for the activation

$$\varphi(z)=\varphi_0(z)+\sum_{k=0}^{r}\xi_kz^k$$

for almost every vector $\xi\in\mathbb{R}^{r+1}$, that is, for all outside a set of Lebesgue measure zero.

> [!notation]
> - $\varphi_0$ — any function with derivatives of all orders, to which a polynomial is added.
> - $\xi$ — the coefficients of the polynomial that is added.
> - $r$ — its degree.
> - $z$ — the input of the activation.

## Remarks

- **Why polynomials.** There is no Lebesgue measure on a space of functions, so "almost every activation" needs a meaning. Here it means that the exceptions can be avoided from every starting point by a random change of finitely many coefficients. The change can be as small as one likes.
- **What it does not say.** It says nothing about one named activation such as the hyperbolic tangent or the ReLU. The exceptional set may contain the activations that people use, and it does contain simple ones for some statements, such as the identity.
- **All shapes at once.** Take the random function $\sum_k\xi_kz^k/k!$ over all $k\ge0$ with independent standard normal $\xi_k$, or add it to any $\varphi_0$. Each statement that holds for typical activations holds for it with probability one, and for all shapes of the network and all numbers of examples at once: for one shape, fix the terms of degree above $r_0$ and count them to $\varphi_0$, and there are countably many shapes.
- **Origin.** This is the idea of a prevalent set, a set that contains almost every point of each translate of some finite-dimensional space ([[sauer1991embedology]], Definition 2.1). They use polynomials as this space for functions that observe a dynamical system (Remark 2.8).
