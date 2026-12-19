---
type: definition
kind: object
axis: algorithm
summary: The normal of the hyperplane of a linear classifier that separates the activations of a layer's inputs that show a concept from the activations of inputs drawn from the same distribution that do not.
source: "[[kim2018tcav]]"
locator: "Section 3.2"
review: draft
---

**Concept activation vector** (CAV). For a concept $C$ given by a set of example inputs $P_C$, and a second set $N$ of inputs drawn from the same distribution without the concept, the concept activation vector at layer $l$ is the normal $\bm{v}^{l}_{C}$ of the hyperplane of a linear classifier that separates the two sets' activations $g_l(x)$:

$$g_l(x) \cdot \bm{v}^{l}_{C} + c > 0 \quad \text{for } x \in P_C, \qquad g_l(x) \cdot \bm{v}^{l}_{C} + c \leq 0 \quad \text{for } x \in N ,$$

with $c$ the intercept of the classifier. In a convolutional network a layer is flattened, so that its activations form one vector in $\mathbb{R}^m$ with $m = w \times h \times c$ for width $w$, height $h$ and $c$ channels.

```quote
When an analyst is interested in a concept $C$ (say, striped textures) they may gather a positive set of example inputs $P_{C}$ (e.g., photos of striped objects) and and a negative set $N$ (e.g., a set of random photos). Then, a binary linear classifier can be trained to distinguish between the layer activations of the two sets: $\{f_{l}(\bm{x}):\bm{x}\in P_{C}\}$ and $\{f_{l}(\bm{x}):\bm{x}\in N\}$. [...] This classifier $\bm{v}^{l}_{C}\in\mathbb{R}^{m}$ is a linear CAV for the concept $C$.
```

> [!notation]
> - $C$ — the concept: the property of an input that its examples show.
> - $P_C$ — the positive examples of the concept: the inputs that show it.
> - $N$ — the negative examples: inputs from the same distribution that do not show the concept.
> - $g_l(x)$ — the activations of layer $l$ on the input $x$, one vector in $\mathbb{R}^m$. The source writes this map $f_l$; the wiki reserves $f$ for the output of the model, so this note writes $g_l$.
> - $\bm{v}^{l}_{C}$ — the concept activation vector of the concept $C$ at layer $l$.
> - $c$ — the intercept of the linear classifier. The source writes it $b$; the wiki reserves $b$ for the bias vector of a layer, so this note writes $c$.
> - $h$ — the height of a convolutional activation map, which the flattened layer of a convolutional network has.

## Remarks

The source of the method states the classifier as a separator of the two sets exactly, and the paper that measures it notes that in practice the classifiers reach 80 to 95 percent accuracy rather than doing so ([[nicolson2024explaining]], Section 2, footnote 1).

The vector depends on the layer and on the negative set. The paper that measures it reports that the vector of one concept in two layers does not have the same effect on the output ([[nicolson2024explaining]], Section 6.1), and that the choice of negative set changes what the vector means ([[nicolson2024explaining]], Abstract and Section 7.2). The vector is a direction found by a probe fitted after training; it is not a component of the model, and a [[Probing classifier|probing classifier]] fitted to the same activations measures what can be read from them, which is a weaker statement.

In a language model the same construction is used with the residual stream activation of a token in place of the activations of a convolutional layer, and the two sets are the true and the false statements: the direction from the mean of the false to the mean of the true statement is the difference-in-means version of the same object ([[marks2024geometry]], Section 5.1), and the methods of [[Activation steering]] take it as their steering vector.