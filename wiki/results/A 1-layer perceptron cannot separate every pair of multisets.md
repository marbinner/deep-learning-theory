---
type: result
summary: There exist two different finite multisets of positive numbers whose sums of per-element rectified linear (ReLU) activations coincide, for any linear mapping without a bias; a GNN layer of one perceptron can never separate them.
rigor: proved
kind: lemma
provenance: published
source: "[[xu2018how]]"
locator: "Lemma 7"
uses: ["[[Multiset]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Consider a [[Message-passing GNN|message-passing GNN]] whose layer is a single perceptron: the layer maps each element of a [[Multiset]] of neighbor features through a linear mapping $A$ without a bias term, applies the rectified linear (ReLU) activation $\varphi$ entry by entry, and sums over the elements. The lemma says there exist two different finite multisets of positive numbers, $M_1$ and $M_2$, such that for every such $A$ the layer gives $M_1$ and $M_2$ the same output. Hence a layer made of one perceptron followed by a sum cannot separate every pair of multisets: the source reads it as network neighborhoods (multisets) that models with 1-layer perceptrons can never distinguish.

> [!notation]
> - $A$ — a linear mapping without a bias term, applied to each element of a multiset before $\varphi$.
> - $M_1$, $M_2$ — the two multisets of positive numbers the lemma produces.
```quote
There exist finite multisets $X_{1}\neq X_{2}$ so that for any linear mapping $W$, $\sum\nolimits_{x\in X_{1}}{\rm ReLU}\left(Wx\right)=\sum\nolimits_{x\in X_{2}}{\rm ReLU}\left(Wx\right).$
```

## Proof

The source proves it in its Appendix F. It takes the two multisets $M_1 = \left\{1,1,1,1,1\right\}$ and $M_2 = \left\{2,3\right\}$ of positive numbers, which sum to the same value, and uses the homogeneity of ReLU: at each coordinate $Aw$ has the same sign for every $w$ in the two multisets, because all their elements are positive, so on that coordinate the sum of $\varphi\left(Aw\right)$ over the multiset is either a sum of zeros or linear in the sum. The sum over the multiset therefore equals $\varphi$ of $A$ applied to the sum of the elements, and the two multisets, having equal sums, give equal outputs. The mechanism is the one the main text names: a 1-layer perceptron can behave much like a linear mapping, so the layers degenerate into simply summing over neighborhood features, and the linear mapping has no bias term to keep the two multisets apart. The source adds that with a bias term and sufficiently large output dimensionality a 1-layer perceptron might distinguish different multisets, but that even with a bias it is not a universal approximator of multiset functions.

## Remarks

The lemma is stated for finite multisets of positive numbers and does not assume an injective aggregation or readout: injectiveness is the property that [[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test|Theorem 3]]'s conditions put on a GNN, the opposite of what this lemma denies of a single perceptron layer. It is why [[GIN update is injective on node-neighborhood pairs]] needs an MLP with at least one hidden layer: the hidden layer restores the distinctions the single perceptron drops. The lemma says the perceptron fails; it does not say any deeper network succeeds, which [[GIN update is injective on node-neighborhood pairs]] shows for the GIN architecture.

The statement says "for any linear mapping `W`"; this note writes $A$ for the source's `W`, $\varphi$ for its `ReLU`, and $M_1$, $M_2$ for its multisets `X_1`, `X_2`, because the wiki's notation reserves `W` for the weight matrix and fixes $\varphi$ as the activation; the quote keeps the source's letters.