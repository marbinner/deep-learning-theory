---
type: paper
title: "Analysis of Boolean Functions"
authors: [Ryan O'Donnell]
year: 2014
venue: "Cambridge University Press"
arxiv: "2105.10386"
doi: "10.1017/CBO9781139814782"
summary: A textbook on the Fourier expansion of Boolean functions on the hypercube, its orthonormal basis of parities, the coefficient and Parseval formulas, influences, and the learning algorithms and hardness results built on them.
review: draft
---

## What it shows

- Defines the Fourier expansion of a real-valued function on the Boolean cube as its unique representation as a real multilinear polynomial in the parity functions, and calls the coefficient of a parity function the Fourier coefficient of the function on that set (Theorem 1.1).
- Proves that the parity functions form an orthonormal basis of the space of real-valued functions on the cube under the inner product that averages the product over the uniform cube (Theorem 1.5), that a Fourier coefficient is the inner product of the function with the corresponding parity (Proposition 1.8), which the source calls a kind of correlation for Boolean-valued functions, and that the squared norm of a function is the sum of its squared Fourier coefficients, Parseval's identity (Parseval's Theorem).
- Defines the influence of a coordinate as the probability that flipping it changes a Boolean function, and proves that it equals the sum of the Fourier weights of the sets that contain the coordinate (Definitions 2.12 and 2.13, Theorem 2.20).
- Shows that a function whose Fourier spectrum is concentrated on sets of degree up to a bound can be learned from random examples in time polynomial in the input dimension raised to that bound, the low-degree algorithm (Section 3.4, Theorem 3.29 and the Low-Degree Algorithm), and uses this to bound the learning time of classes of small total influence or small noise sensitivity (Corollaries 3.32 and 3.34).
- Presents the Goldreich-Levin algorithm, which finds all noticeably large Fourier coefficients from queries (Section 3.5), and the applications of the Fourier expansion to pseudorandomness, property testing, hardness of approximation and social choice in later chapters.

## Limits

The book is a textbook of theoretical computer science. It treats Boolean functions on the uniform cube and the Fourier expansion over the reals; it does not study neural networks, training algorithms, or targets on continuous inputs. Its learning results are about query and random-example access to an arbitrary Boolean function, not about gradient descent on a parameterized model. The chapter on Gaussian space (Chapter 11) is a separate basis for functions of Gaussian inputs, which this wiki keeps on [[Hermite polynomials]].
