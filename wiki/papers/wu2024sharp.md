---
type: paper
title: "Sharp Analysis of Power Iteration for Tensor PCA"
authors: ["Yuchen Wu", "Kangjie Zhou"]
year: 2024
venue: "Journal of Machine Learning Research 25(195)"
arxiv: "2401.01047"
url: "http://jmlr.org/papers/v25/24-0006.html"
summary: "Bounds the number of tensor power iterations from a random start on both sides, also for signals a little too weak to be found at once, where the iteration waits for a lucky step."
review: draft
---

## What it shows

One noisy tensor of order $\kappa$ with a planted direction is given, and power iteration runs on it from a random unit vector. The signal is measured by $\gamma_d$, which is the signal strength divided by $d^{(\kappa-1)/2}$.

> [!notation]
> - $\kappa$ — the order of the tensor.
> - $\gamma_d$ — the signal strength divided by $d^{(\kappa-1)/2}$.

- **Theorem 2.1**: if $\gamma_d$ tends to zero more slowly than $(\log d)^{-(\kappa-2)/2}$, or grows more slowly than every power of $d$, there are lower and upper bounds on the number of iterations that hold with probability tending to one ([[Tensor power iteration from a random start takes a time that is exponential in an inverse power of a weak signal]]).
- **Theorem 2.2**: a stopping rule that compares two iterates finds the planted direction within the same bounds, without knowledge of the signal.
- **Section 3**: the overlap with the planted direction follows a scalar recursion with a new Gaussian variable at every step. For a weak signal the iteration therefore waits until one of these variables is large.

## Limits

- For a weak signal the two bounds have different constants in the exponent.
- The analysis covers a number of iterations that is polynomial in the dimension. Remark 2.1 conjectures that weaker signals need more.
- The algorithm uses the whole tensor in every step. The paper has no result on fresh samples, on a learning rate or on several starts.
