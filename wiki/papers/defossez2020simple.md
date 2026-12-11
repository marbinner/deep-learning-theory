---
type: paper
title: "A Simple Convergence Proof of Adam and Adagrad"
authors: ["Alexandre Défossez", "Léon Bottou", "Francis Bach", "Nicolas Usunier"]
year: 2020
venue: "Transactions on Machine Learning Research (TMLR)"
arxiv: "2003.02395"
summary: A unified convergence proof for Adam and Adagrad on smooth non-convex objectives with bounded gradients, with an explicit bound, and the observation that Adam with default parameters does not converge.
review: draft
---

## What it shows

> [!notation]
> - $\beta_1$, $\beta_2$ — the exponential decay rates of the first and second moment estimates of [[Adam]]; the sources write them `${\beta}_{1}$` and `${\beta}_{2}$`.
> - $N$ — the number of optimization steps.

- **Convergence of Adam and Adagrad** (Theorems 1-4, Section 4): on a smooth objective that is bounded below with almost surely bounded stochastic gradients, the iterates of Adagrad and of Adam, with or without heavy-ball momentum, reach a critical point at a rate that decays like the inverse square root of the number of steps up to a logarithm, in expectation, with the bound explicit in the number of parameters, the number of steps, the constants of the problem and the parameters of the optimizer; the dependence on the momentum decay rate is $O((1-\beta_1)^{-1})$, better than the $O((1-\beta_1)^{-3})$ and $O((1-\beta_1)^{-5})$ of previous bounds for Adagrad and Adam.
- **Adam with default parameters does not converge** (Section 4.3, "Adam and Adagrad are twins"): to reach the best rate of its bound Adam has to be given a step size that decays like the inverse square root of the number of steps and a second-moment decay that grows like $1 - 1/N$, which makes its bound that of Adagrad; with the default parameters it does not converge and, like constant step-size SGD, moves away from its initialization faster than Adagrad, which the source offers as a possible reason for its practical success.
- **The bound depends on the number of parameters** (Section 4.2): the right-hand side grows with the number of parameters because the proof bounds one coordinate at a time; the source notes that the scalar version of Adagrad does not have this dependence but is rarely used.

## Limits

- The theorems assume an almost sure uniform sup-norm bound on the stochastic gradients, which the source itself calls a strong assumption; it rules out, for example, the gradient noise of a network on data with heavy tails.
- The objective is not assumed convex, but the guarantee is on the expected squared norm of the gradient at a randomly chosen iterate, not on the distance to a minimizer, and says nothing about which solution of a non-convex problem training reaches.
- The claim that Adam with default parameters does not converge follows from the shape of the bound, not from a counterexample; the counterexamples of Adam's non-convergence are [[reddi2018convergence]]'.
