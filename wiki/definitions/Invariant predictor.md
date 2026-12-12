---
type: definition
kind: property
summary: "A representation on which one classifier is optimal in every environment of a set: the conditional law of the label given the representation is the same in all of them."
axis: architecture
source: "[[arjovsky2019invariant]]"
locator: "Definition 3"
review: draft
---

A representation $\psi$ of the inputs **elicits an invariant predictor** across a set of environments $\mathcal{E}$ when there is a classifier $g$ of the representation that is simultaneously optimal for every environment in $\mathcal{E}$:

$$g \in \arg\min_{\bar g} R^{e}(g \circ \psi) \qquad \text{for all environments } e \text{ in } \mathcal{E},$$

where $R^{e}$ is the risk under environment $e$. For losses such as the mean squared error and the cross-entropy, whose optimal classifiers are conditional expectations, the source states that this holds if and only if the conditional expectation of the label given the representation is the same in every environment, over the intersection of the supports of the representations.

```quote
We say that a data representation $\Phi:\mathcal{X}\to\mathcal{H}$ elicits an invariant predictor $w\circ\Phi$ across environments $\mathcal{E}$ if there is a classifier $w:\mathcal{H}\to\mathcal{Y}$ simultaneously optimal for all environments, that is, $w\in\argmin_{\bar{w}:\mathcal{H}\to\mathcal{Y}}R^{e}(\bar{w}\circ\Phi)$ for all $e\in\mathcal{E}$.
```

> [!notation]
> - $\psi$ — a representation: a map of the inputs to a new feature space.
> - $g$ — a classifier of the representation.
> - $\mathcal{E}$ — a set of environments.
> - $e$ — one environment of the set: one distribution over inputs and labels.

## Remarks

- The source writes the representation as a bold `Phi`, the classifier as `w` and the risks as `R` with a superscript environment; this note writes $\psi$ and $g$ because the wiki reserves $\varphi$ for the activation function and $w$ for a weight vector. The property itself is unchanged: a predictor is invariant when it factors through a representation that elicits an invariant predictor.
- The definition says nothing about how the representation is found: it is a property of a pair (representation, classifier) and a set of environments.
- [[arjovsky2019invariant]] state that for the mean squared error and the cross-entropy the property is equivalent to the equality of the conditional expectations of the label given the representation across the environments, which is the form in which the property is read.
- [[kamath2021invariant]] state the same definition and call such a representation invariant over the set of environments.