---
type: assumption
summary: An abc-parametrization of an MLP whose preactivations and activations have order-one coordinates at initialization and whose activations and logits stay bounded throughout training as the width tends to infinity.
axis: regime
source: "[[yang2021feature]]"
locator: "Section 3.2"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a [[Multilayer perceptron]] of width $m$ in an abc-parametrization: each weight matrix is parametrized as $W^{(l)} = m^{-a^{(l)}} w^{(l)}$, each entry of the trainable parameter is initialized with variance $m^{-2\beta^{(l)}}$, and training runs with learning rate $\eta m^{-c}$, where $\eta$ does not depend on $m$. The parametrization is **stable** if, as $m \to \infty$, the preactivations and activations have order-one coordinates at initialization and their coordinates and the logits stay bounded throughout the course of training.

> [!notation]
> - $a^{(l)}$ — the power of $m$ by which the weight matrix of layer $l$ is divided in the parametrization.
> - $\beta^{(l)}$ — half the exponent of $m$ in the initialization variance of the trainable parameter of layer $l$: the source's $b_l$.
> - $c$ — the power of $m$ by which the learning rate is multiplied: the learning rate is $\eta m^{-c}$.

```quote
We will only consider abc-parametrizations such that, as $n\to\infty$, 1) the preactivations $\{h^{l}\}_{l}$ and activations $\{x^{l}\}_{l}$ have $\Theta(1)$ coordinates at initialization, and 2) their coordinates and the logit $f(\xi)$ all stay $O(1)$ throughout the course of SGD. [...] We call any such parametrization stable (see Definition H.4 for a formal definition). Thus unstable parametrizations are of no practical interest.
```

## Remarks

- Stability is a condition on the regime: it says the width-scaling exponents are chosen so that nothing blows up as the width grows. The source characterizes it by a finite list of inequalities on the exponents, collected in [[Stability exponent]].
- The source's formal definition (Definition H.4) requires the $\Theta(1)$ initialization bounds for every nonzero input, and the $O_\star(1)$ bounds for any training routine and any time, with constants that may depend on the routine, the time, the input and the initial function values; $O_\star$ is the source's big-O that holds almost surely (its Definition H.2). This note states the condition as the source's Section 3.2 does.
- A parametrization with a learning rate that is too large for its exponents is unstable and its logits blow up; the source shows this for the standard parametrization in its Theorem 4.1.
- This wiki writes the initializations with $\beta^{(l)}$ where the source writes $b_l$, because $b^{(l)}$ is the bias vector of layer $l$ throughout the wiki.