---
type: definition
kind: procedure
axis: algorithm
summary: The test that measures, over a whole class of inputs, the fraction whose output rises when the activations are pushed a little along a concept's direction.
source: "[[kim2018tcav]]"
locator: "Section 3.4"
assumes: ["[[Concept activation vector]]", "[[Activation steering]]"]
review: draft
---

**Testing with CAVs**, or **TCAV**, turns a [[Concept activation vector|concept vector]] into a number attached to a class. Let $\mathbb{X}_k$ be the inputs of one class $k$ and $h_{l,k}$ the network's output for that class computed from the activations of layer $l$. The conceptual sensitivity of one input is the directional derivative of that output along the concept's vector,

$$s_{l,k}(x) = \nabla h_{l,k}\bigl(g_l(x)\bigr) \cdot \bm{v}^{l}_{C},$$

and the TCAV score of the concept for the class is the fraction of the class's inputs with a positive derivative,

$$\mathrm{tcav}_{C,k,l} = \frac{\bigl|\{x \in \mathbb{X}_k : s_{l,k}(x) > 0\}\bigr|}{\bigl|\mathbb{X}_k\bigr|}.$$

The score depends only on the signs of the derivatives, is in $[0, 1]$, and is a statement about the layer $l$ in which the vector was found. A two-sided $t$-test over the TCAV scores of typically 500 training runs — the same positive set against different random negative sets — decides whether a score differs from a TCAV score of 0.5, with a Bonferroni correction over the two hypotheses.

```quote
Let $k$ be a class label for a given supervised learning task and let $X_{k}$ denote all inputs with that given label. We define the TCAV score to be [...] i.e. the fraction of $k$-class inputs whose $l$-layer activation vector was positively influenced by concept $C$, ${\mbox{TCAV}{\mbox{\small\hskip-0.92505ptq}}}_{C,k,l}\in[0,1]$. Note that ${\mbox{TCAV}{\mbox{\small\hskip-0.92505ptq}}}_{C,k,l}$ only depends on the sign of $S_{C,k,l}$, one could also use a different metric that considers the magnitude of the conceptual sensitivities.
```

> [!notation]
> - $\mathbb{X}_k$ — the inputs of the class $k$.
> - $h_{l,k}$ — the network's output for the class $k$, computed from the activations of layer $l$.
> - $g_l(x)$ — the activations of layer $l$ on the input $x$, as in [[Concept activation vector]].
> - $s_{l,k}(x)$ — the conceptual sensitivity of the input $x$: the directional derivative of the class's output along the concept vector. The source writes it with the letter the wiki gives to the training sample.
> - $\mathrm{tcav}_{C,k,l}$ — the TCAV score of the concept $C$ for the class $k$ in the layer $l$.

## Remarks

The source writes its score with a subscript marking it a quantity, and puts the layer last in its derivative; this note keeps the symbols of [[Concept activation vector]] in one order and leaves the subscript out, as it marks no different quantity. The derivative is a limit of a ratio, and the source computes it at the input's own activation by one pass forward and one back.

The procedure needs the layer, the class and the negative set of the concept vector, and the score changes with each of them: [[The striped concept's TCAV score for a class changes sign across the layers of one ResNet-50]] reports layers of one network giving contradictory scores for one concept, and [[A concept vector found from one concept's examples also separates the activations of a concept that co-occurs with it]] reports a high score for a concept that a class's prediction does not use. The significance test is against vectors of random probe datasets, which removes the vectors a random set of images would produce and not the ones a co-occurring concept produces.