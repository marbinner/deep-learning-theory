---
type: paper
title: "On a model of associative memory with huge storage capacity"
authors: [Mete Demircigil, Judith Heusel, Matthias Löwe, Sven Upgang, Franck Vermet]
year: 2017
venue: "Journal of Statistical Physics 168(2), 288–299"
arxiv: "1702.01929"
summary: 'Proves a storage-capacity theorem for the generalized Hopfield model with a polynomial interaction function: with interaction $F(x) = x^n$ the model stores of order $N^{n-1}$ patterns.'
review: draft
---

## What it shows

- Studies the generalized Hopfield model with interaction function $F$ and binary states, with update rule that flips the spin of unit $i$ to the sign of the sum over patterns of the difference of $F$ at the field with unit $i$ on and off.
- Records Krotov & Hopfield's assertion (Theorem 1.1) that with $F(x) = x^n$ one can store up to $M = \alpha_n N^{n-1}$ patterns if small retrieval errors are tolerated, and proves for the $n$-body dynamics of Eq. (2) that $M = \frac{N^{n-1}}{c_n \log N}$ patterns for $c_n > 2(2n-3)!!$ can be stored if one wants a stored pattern to be a fixed point of the dynamics with probability converging to one (Theorem 1.2).
- Proves a retrieval-correction result: a pattern drawn from a Hamming ball of radius $\rho N$ around a stored pattern is corrected back to that pattern with probability converging to one, under the condition on $\alpha$ that Theorem 1.3 states (for the exponential interaction).

## Limits

- The theorems are for binary states; the capacity theorems are for polynomial interactions $F(x)=x^n$ (for the $n$-body dynamics) and the correction theorem for the exponential interaction $F(x)=\mathrm{e}^x$; the retrieval-correction result is for patterns within a Hamming ball of the stored pattern.
- The constants in the capacity bounds are not explicit: Theorem 1.2 gives $c_n > 2(2n-3)!!$ as a condition on the constant $c_n$, not its value.

> [!notation]
> - $N$ — the number of neurons of the generalized Hopfield model.
> - $M$ — the number of stored patterns of the generalized Hopfield model.
> - $F$ — the interaction function of the energy of the generalized Hopfield model: the function of the field that the energy sums over the patterns.
> - $\alpha_n$ — the constant of the storage capacity of the generalized Hopfield model with interaction $F(x) = x^n$ when small retrieval errors are tolerated: $M = \alpha_n N^{n-1}$ patterns.
> - $c_n$ — the constant of the storage capacity of the generalized Hopfield model with interaction $F(x) = x^n$ when a fixed pattern must be a fixed point: $M = N^{n-1}/(c_n \log N)$ patterns for $c_n > 2(2n-3)!!$.
> - $\rho$ — the fraction of neurons that may differ from a stored pattern: the radius of the Hamming ball, in units of $N$, from which a corrupted pattern is drawn.