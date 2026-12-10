---
type: paper
title: "Analysis of Boolean Functions"
authors: [Ryan O'Donnell]
year: 2014
venue: "Cambridge University Press"
arxiv: "2105.10386"
doi: "10.1017/CBO9781139814782"
url: "https://www.cs.cmu.edu/~odonnell/papers/Analysis-of-Boolean-Functions-by-Ryan-ODonnell.pdf"
summary: A textbook on Boolean functions whose Gaussian-space chapter defines the Hermite polynomials, proves that they form a complete orthonormal basis of the Gaussian $L^2$ space, and develops the Hermite expansion and Plancherel's formula.
review: draft
---

## What it shows

- Chapter 11 works in Gaussian space, the space of square-integrable functions of standard Gaussian inputs, and develops it as the continuous analogue of the Fourier analysis of Boolean functions (Section 11.1).
- Defines the probabilists' Hermite polynomials by their generating function and the Rodrigues formula, and the normalized polynomials obtained by dividing by the square root of the factorial (Definition 11.29).
- Proves that the normalized polynomials form a complete orthonormal basis of the square-integrable functions of one Gaussian variable (Proposition 11.30), and that their products over multi-indices form a complete orthonormal basis of the functions of a Gaussian vector (Proposition 11.33).
- Defines the Hermite expansion and its coefficients, proves the Plancherel formula for the expansion, and derives from it the action of the Gaussian noise operator on each degree (Definition 11.34, Proposition 11.36, Proposition 11.37).

## Limits

- The chapter is background for a book on Boolean functions; it does not treat learning, and it states nothing about neural networks or estimators.
- The material is developed for the standard Gaussian measure on $\mathbb{R}^n$; it gives no expansion for another input distribution.
- The book does not state the identity that a Hermite coefficient is an expected derivative; the Gaussian chapter gives the derivative formula for the polynomials as Exercise 11.10, and the identity is used, not proved, in the papers this wiki cites.