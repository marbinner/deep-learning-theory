---
type: paper
title: "Multilayer feedforward networks with a nonpolynomial activation function can approximate any function"
authors: ["Moshe Leshno", "Vladimir Ya. Lin", "Allan Pinkus", "Shimon Schocken"]
year: 1993
venue: "Neural Networks"
doi: 10.1016/S0893-6080(05)80131-5
summary: "Proves that a single-hidden-layer network whose locally bounded piecewise continuous activation is not a polynomial can approximate every continuous function on every compact set, and that a polynomial activation cannot."
review: draft
---

## What it shows

- **Theorem 1.** For an activation in the class of locally essentially bounded functions whose discontinuities have closure of Lebesgue measure zero, the span of the functions obtained by composing it with an affine function is dense in the continuous functions on the whole space if and only if the activation is not an algebraic polynomial almost everywhere.
- **Proposition 1.** For a non-negative finite measure with compact support and a density, the same span is dense in $L^p$ for $1 \le p < \infty$ if and only if the activation is not a polynomial almost everywhere.
- **The role of the threshold.** The paper shows by the example $\sigma(x) = \sin x$ that without a threshold the non-polynomial condition is not enough: the functions $\sin(w \cdot x)$ are odd and cannot approximate an even function.

## Limits

- The theorem is an existence statement about the closure of the set of networks; it gives no bound on the number of hidden units and no rate, and it says nothing about training.
- It requires a threshold (a bias) in every unit. Without it the result fails, as the sine example shows.
- The activation may be discontinuous, but its set of discontinuities must have closure of measure zero, and it must be locally essentially bounded.
