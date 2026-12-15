---
type: assumption
summary: "Compare finitely many zero-output networks on the same rotated triple, with ReLU or a smooth approximation and a fixed step for each start."
axis: [architecture, initialization]
assumes: ["[[A rotated triple with independent label flips]]", "[[Zero readout and hidden biases for an odd target]]", "[[Gradient descent (definition)]]", "[[Fixed finite width]]"]
models: ["[[Sparse parity]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Sparse parity]]", "[[Predicting the learned function from early training]]", "[[Saddle-to-saddle dynamics]]"]
review: draft
---

Use [[A rotated triple with independent label flips]] and [[Zero readout and hidden biases for an odd target]]. Take a fixed finite list of starts independent of the training examples. Each candidate uses [[Hidden units with a linear odd part]], with either [[ReLU]] or the smooth activation

$$\varphi(z)=\tfrac12\left(z+\sqrt{z^2+1/4}\right).$$

Both have $\varphi(z)-\varphi(-z)=z$. Require nonzero initial preactivations on every vertex for ReLU. For each candidate freeze the learning rate at

$$\eta=\frac4{1+\chi},\qquad
\chi=\frac1{md}\sum_{j=1}^m\lVert w_j(0)\rVert^2.$$

Use the same training pairs for all candidates and all [[Gradient descent (definition)|full-batch updates]] on half the mean [[Squared loss|squared loss]]. All parameters are trainable. Use derivative zero at the ReLU kink if reached during training.

> [!notation]
> - $\chi$ — average squared incoming weight coordinate at initialization.
> - $z$ — scalar activation argument, indexed for a unit's scaled input before the bias, and coefficient in the activation difference.

## Remarks

A Gaussian start draws the incoming weight coordinates independently from a standard normal law. It gives strict initial signs almost surely on finite support. One can condition on a fixed list of weights before taking the sample-size limit. All widths and the dimension are fixed in that limit.
