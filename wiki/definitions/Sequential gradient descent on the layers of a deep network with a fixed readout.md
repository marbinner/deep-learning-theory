---
type: definition
kind: procedure
axis: algorithm
summary: Full-batch gradient descent on a deep network whose readout stays fixed, in which the hidden layers are trained one after the other from the input up, each for a fixed number of steps.
source: "[[dandi2026deep]]"
locator: "Appendix A, Eq. (23)"
review: draft
---

Let $f(x) = a^\top z^{(L)}(x)$ be a fully connected network with $z^{(0)}(x) = x$ and $z^{(l)}(x) = \varphi(W^{(l)} z^{(l-1)}(x))$. The readout $a$ stays at its initial value throughout. **Sequential gradient descent** trains $W^{(1)}$ first, for $T_1$ steps of full-batch gradient descent with learning rate $\eta$ on a fixed training set, then $W^{(2)}$ for $T_2$ steps, and so on up to $W^{(L)}$. While one matrix is trained, the matrices below it keep their trained values and the matrices above it their initial values. The gradient of a layer passes through the untrained layers above it.

> [!notation]
> - $a$ — the readout: the output weights of the network, which are not trained.
> - $z^{(l)}(x)$ — the output of layer $l$ on the input $x$, with $z^{(0)}(x) = x$.
> - $T_l$ — the number of steps for which layer $l$ is trained.

```quote
The final readout $a_{L}\in\mathbb{R}^{p_{L}}$ is fixed throughout training; the weight matrices $W_{\ell}$ are updated layer-wise.
```

## Remarks

- [[Layer-wise gradient descent]] is the two-layer procedure that trains the hidden weights and then the output weights. Here the output weights are not trained, and there may be any number of hidden layers.
- In [[Layer-by-layer ridge training on the first patch of a hierarchy]] a layer is trained to predict the label directly, and the layers above it are left out.
