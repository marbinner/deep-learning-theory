---
type: result
summary: On WikiText-103, Jacobian regularization reduced a DEQ-Transformer's inference function evaluations from 30 to 12 and its training time from 3.1 to 1.5 times that of Transformer-XL.
rigor: empirical
provenance: published
source: "[[bai2021stabilizing]]"
locator: "Section 5.2, Table 1"
about: ["[[Deep equilibrium models]]"]
assumes: ["[[Deep equilibrium model]]", "[[Stable equilibrium layer]]", "[[Broyden's method for a fixed point]]", "[[WikiText-103]]", "[[Autoregressive next-token objective]]", "[[Jacobian regularization of an equilibrium layer]]"]
quantity: ["[[Number of function evaluations]]"]
review: draft
---

In the WikiText-103 language model of [[bai2021stabilizing]], a [[Deep equilibrium model]] trained with [[Jacobian regularization of an equilibrium layer]] reached a test perplexity of 24.9 with 12 [[Number of function evaluations|function evaluations]] at inference, against 24.0 with 30 function evaluations for the unregularized DEQ-Transformer. Its training time fell from $3.1$ to $1.5$ times that of a Transformer-XL used as the time benchmark.

```quote
Compared to the original DEQ models, there are two major improvements. First, we significantly reduce the NFEs required for DEQ-Transformer models while maintaining competitive accuracy. [...] the speed of a DEQ-Transformer is significantly accelerated: training time goes from $3.1\times$ to $1.5\times$.
```

## Method

The source trains a 98M-parameter DEQ-Transformer on WikiText-103 for 250K steps, with Broyden's method for the fixed-point solve, and compares it with an unregularized DEQ-Transformer of the same size and with an 18-layer Transformer-XL (Table 1). The regularized model is the Post-LN variant, which reaches 24.9 test perplexity with 12 inference function evaluations at $1.5\times$ the training time of the Transformer-XL; the unregularized Post-LN model reaches 24.0 with 30 evaluations at $3.1\times$. The penalty is applied stochastically, with its probability or strength increased over training (Section 5). The source reports one run per configuration.

## Remarks

- The comparison is between two configurations of the source's own implementation, not between a DEQ and a network of a different family. The regularized model is slightly worse in perplexity (24.9 against 24.0) and much cheaper in evaluations and time.
- The source says the penalty "does not fundamentally solve the growing instability problem, but only empirically alleviates it" (Section 5.5), and that its effect depends on the architecture.
