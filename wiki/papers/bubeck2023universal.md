---
type: paper
title: "A Universal Law of Robustness via Isoperimetry"
authors: [Sébastien Bubeck, Mark Sellke]
year: 2023
venue: Journal of the ACM 70(2), 1–18
arxiv: "2105.12806"
doi: 10.1145/3578580
summary: Proves that fitting data below the noise level with a smooth model needs on the order of the number of samples times the input dimension in parameters, for any smoothly parametrized class.
review: draft
---

## What it shows

- A lower bound on the number of parameters of a smoothly parametrized class that contains a function fitting $n$ samples in dimension $d$ below the noise level with a bounded Lipschitz constant: that constant is at least of order the square root of $nd/p$, up to logarithmic factors, with high probability over the sample. The statement is [[Parameter lower bound for a smooth fit]].
- The bound is attained: a sum of radial basis functions, determined by the $n(d+1)$ numbers that the sample consists of, fits any labels with a Lipschitz constant of order one. The statement is [[A radial basis interpolant attains the parameter bound]].
- The same bound for multi-layer networks with fixed one-Lipschitz nonlinearities and polynomially bounded weights, where it grows as the square root of $nd$ over the product of the depth and the number of parameters. The statement is [[A deep network that fits smoothly needs on the order of n d parameters]].
- The polynomial bound on the weights is necessary: with unbounded weights there is a three-layer network, with one free parameter and a fixed nonlinearity, that fits three quarters of the labels of a random sample on the sphere with a Lipschitz constant of order the power three halves of the dimension. The statement is [[Without a bound on the weights the parameter bound fails]].
- The bound also gives a generalization guarantee for classes of Lipschitz functions, through a data-dependent Rademacher complexity that grows with the Lipschitz constant times the square root of the logarithm of the size of the class over $nd$, rather than over $n$.

## Limits

- The result bounds the training error and the Lipschitz constant. It says nothing about robust generalization error, which is what the experiments it discusses measure; the paper calls the comparison with those experiments, in Section 1.1, highly speculative.
- The bound is in the Euclidean norm, while the experiments on robust accuracy that the paper compares with are for $\ell_\infty$ perturbations; the paper expects a variant for $\ell_\infty$ but does not prove one.
- The noise assumption is needed: without it a smooth function in the class could fit the data exactly, and no lower bound on the size of the class would follow. The paper writes that it believes versions without noise might hold, but that these would need to consider the dynamics of learning rather than representational power.
- The parameters are assumed bounded by a polynomial in $n$ and $d$. The paper shows this restriction is necessary for bounded-depth networks, in particular for the three-layer network of its counterexample, and that some restriction is necessary in the most general case; its counterexample uses a nonlinearity that it does not describe explicitly.
- The paper does not prove the conjecture of Bubeck, Li and Nagaraj for two-layer networks with arbitrarily large weights, which was the starting point.
