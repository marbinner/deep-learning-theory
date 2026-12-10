---
type: paper
title: "Automatic differentiation in machine learning: a survey"
authors: [Atilim Gunes Baydin, Barak A. Pearlmutter, Alexey Andreyevich Radul, Jeffrey Mark Siskind]
year: 2018
venue: Journal of Machine Learning Research 18(153), 1–43
arxiv: "1502.05767"
summary: Surveys automatic differentiation, the two modes of accumulating the chain rule, and what it costs compared with numerical and symbolic differentiation.
review: draft
---

## What it shows

- Distinguishes automatic differentiation from numerical differentiation, which approximates a derivative by a finite difference and needs $O(n)$ evaluations for a gradient in $n$ dimensions, and from symbolic differentiation, whose expressions can grow exponentially (Section 2).
- Defines forward and reverse accumulation, the second of which complements every intermediate value with its adjoint and computes the derivative of a scalar output in one pass over the graph in reverse (Section 3.2).
- Reports the operation count: for a function from $\mathbb{R}^{n}$ to $\mathbb{R}^{m}$ the reverse mode computes the Jacobian in at most $m$ times a constant under six times the cost of evaluating the function, typically between two and three times, against $n$ times the same constant for the forward mode, which the paper attributes to Griewank and Walther (2008) (Section 3.2).
- Reports the storage cost of the reverse mode: it grows in the worst case in proportion to the number of operations of the function that is differentiated (Section 3.2).
- Places backpropagation as reverse-mode automatic differentiation of a scalar objective (Section 4.2), and traces its history through Linnainmaa, Werbos, Speelpenning and Rumelhart, Hinton and Williams (Section 3.3).

## Limits

The paper is a survey. The operation count is reported from Griewank and Walther (2008), which the paper does not prove; the storage count is stated without a proof or a citation. Both hold for a function built from elementary operations whose derivatives are known, and the paper states no rate at which the constants grow with the depth of a graph.
