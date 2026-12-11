---
type: result
summary: A wide feedforward or recurrent network of any standard architecture, with Gaussian weights and biases and controlled nonlinearities, converges to a Gaussian process in its finite-dimensional distributions.
rigor: proved
kind: corollary
provenance: published
source: "[[yang2019tensor]]"
locator: "Corollary 5.6"
assumes: ["[[Standard architecture]]", "[[Controlled nonlinearity]]", "[[Gaussian weight matrices with variance scaled by the width]]", "[[Gaussian biases of a network]]", "[[Wide hidden layers]]"]
independent-of: [data, target, objective, algorithm]
review: draft
---

Let a network have a [[Standard architecture]], with every weight matrix drawn as in [[Gaussian weight matrices with variance scaled by the width]] and every bias drawn as in [[Gaussian biases of a network]], and let all of its nonlinearities be [[Controlled nonlinearity|controlled]]. The input $x$ is deterministic, and the input embedding $W^1x$ is Gaussian because $W^1$ is. Let its hidden widths tend to infinity as in [[Wide hidden layers]]. Then, over any finite set of inputs, its output converges in distribution to a Gaussian process: the outputs on the finite set are jointly Gaussian in the limit.

```quote
If its nonlinearities are controlled (Definition 5.3), then a (possibly recurrent) neural network of standard architecture converges to a Gaussian process in finite-dimensional distribution [...] in the sense of Definition 2.1 as its widths go to infinity and each of its weights $W$ and biases $b$ are randomized as $W_{\alpha\beta}\sim\mathcal{N}(0,\sigma_{W}^{2}/n),b_{\alpha}\sim\mathcal{N}(\mu_{b},\sigma_{b}^{2})$ for a collection of sampling hyperparameters $\{\sigma_{W}\}_{W},\{\mu_{b},\sigma_{b}\}_{b}$.
```

## Proof

In the source, Section 5: write the computation of the network on the finite set of inputs as a [[Netsor program]], whose dimensions are the widths, and apply [[The output of a Netsor program converges to a Gaussian with a computable covariance]] to its outputs. Appendix A writes out multilayer perceptrons, recurrent networks, convolutions, pooling, skip connections, batch normalization, layer normalization and attention.

## Remarks

- Convergence is in finite-dimensional distributions. The source says that convergence in distribution in a topology on functions would need tightness, which it does not show (footnote 9 of Corollary 5.6).
- The limit is a Gaussian process whose covariance the recursion of the master theorem computes; for a multilayer perceptron it is the [[Neural network Gaussian process (definition)|neural network Gaussian process]] of [[lee2018deep]] and [[matthews2018gaussian]].
- The statement is about a network at initialization. It says nothing about a trained network, and it names no target, objective or algorithm for that reason.
- The source also states the result for parameter-dependent nonlinearities, such as layer normalization and attention, under its rank-stability assumption (Theorem C.4, Assumption C.3).
