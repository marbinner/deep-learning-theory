---
type: paper
title: "SGD learning on neural networks: leap complexity and saddle-to-saddle dynamics"
authors: [Emmanuel Abbe, Enric Boix-Adsera, Theodor Misiakiewicz]
year: 2023
venue: "Proceedings of the 36th Conference on Learning Theory (COLT 2023), PMLR 195:2552-2623"
arxiv: "2302.11055"
summary: Introduces the leap complexity of a low-dimensional target, conjectures that it sets the time complexity of online SGD on regular networks, and proves a version for two-layer networks on Gaussian inputs.
review: draft
---

## What it shows

Let the target be $f_\star(x) = h_\star(z)$ with $z = Mx$ the projection of the input on $P$ latent coordinates, on isotropic Gaussian or Boolean inputs.

- Defines the leap complexity $\mathrm{Leap}(h_\star)$: the smallest number $k$ such that the non-zero Hermite or Fourier monomials of $h_\star$ can be ordered so that each adds at most $k$ to the 1-norm of its new coordinates, counting a coordinate with multiplicity in the Gaussian case (so that $\mathrm{Leap}(\mathrm{He}_k(z_1)) = k$) (Definition 1).
- Conjectures that a fully connected network with $\mathrm{poly}(d)$ edges and rotationally invariant weight initialization, trained by online SGD on the square loss, reaches risk $\varepsilon$ in $\tilde\Theta(d^{\max(\mathrm{Leap}(h_\star),2)})$ total time — $\tilde\Theta(d^{\max(\mathrm{Leap}(h_\star),2)-1})$ steps — for all but a measure-zero set of targets, and that no fewer steps suffice (Conjecture 1).
- Proves a version for two-layer networks on Gaussian inputs, trained layerwise by projected online SGD: Theorem 1 aligns the first layer for any single monomial of total degree $D$ in $\tilde\Theta(d^{D-1})$ steps, and Corollary 1 then fits the second layer for the two monomials $z_1\cdots z_D$ and $\mathrm{He}_D(z_1)$.
- For a nested sum of monomials whose largest leap is $D$, Theorem 2 aligns the first layer in $\tilde\Theta(d^{D-1})$ steps, and Corollary 2 fits the second layer for the multilinear class of Eq. (12).
- Proves lower bounds for other algorithms: any linear method needs $\Omega(d^D)$ samples for a degree-$D$ target, and the correlational statistical query complexity is at least of order $d^{\mathrm{Leap}}$ in the Boolean case and $d^{\mathrm{Leap}/2}$ in the Gaussian case (Propositions 1 and 2).
- Relates the leap complexity to the information exponent: it writes that the information exponent of Ben Arous, Gheissari and Jagannath captures the correlation at a typical initialization, while the leap controls the whole trajectory through several saddles (Section 1.3).

> [!notation]
> - $h_\star$ — the target as a function of the $P$ latent coordinates.
> - $z$ — the vector of $P$ latent coordinates of an input.
> - $M$ — the $P \times d$ matrix that projects an input on its latent coordinates.
> - $P$ — the number of latent coordinates of the target.
> - $D$ — the total degree of a monomial target.
> - $\mathrm{Leap}(h_\star)$ — the leap complexity of the target $h_\star$.
> - $\mathrm{He}_k$ — the $k$-th Hermite polynomial.
> - $\mathrm{poly}(d)$ — a number bounded by a polynomial in $d$.
> - $\varepsilon$ — the accuracy that the risk reaches.

## Limits

- The proved results cover a representative class of targets, nested sums of monomials, and a modified algorithm: layerwise training with a projection of the first-layer weights. The paper says the general conjecture and vanilla SGD remain open.
- The number of latent coordinates is fixed, $P = O_d(1)$, and the data are isotropic Gaussian or Boolean; the paper leaves other distributions and larger $P$ open.
- The lower bounds are for linear methods and correlational statistical queries, not for online SGD itself.
