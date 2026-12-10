---
type: assumption
summary: The aggregation over neighbor features, the update that combines it with the node's own features and the graph-level readout are all injective.
axis: architecture
source: "[[xu2018how]]"
locator: "Theorem 3"
review: draft
---

A [[Message-passing GNN|message-passing GNN]] satisfies this condition when its layer update has the form

$$h_v^{(l)} = \psi\Big(h_v^{(l-1)},\ g\big(\{h_u^{(l-1)} : u \in N_G(v)\}\big)\Big)$$

with $g$, which acts on the multiset of neighbor features, and $\psi$ both injective, and its graph-level readout, which acts on the multiset of final node features $\{h_v^{(L)}\}$, is also injective.

> [!notation]
> - $g$ — the aggregation over the multiset of neighbor features.
> - $\psi$ — the update that combines the node's own features with the aggregation.

```quote
$\mathcal{A}$ aggregates and updates node features iteratively with $h_{v}^{(k)}=\phi\left(h_{v}^{(k-1)},f\left(\left\{h_{u}^{(k-1)}:u\in\mathcal{N}(v)\right\}\right)\right),$ where the functions $f$, which operates on multisets, and $\phi$ are injective. [...] $\mathcal{A}$'s graph-level readout, which operates on the multiset of node features $\left\{h_{v}^{(k)}\right\}$, is injective.
```

## Remarks

The source writes the aggregation `f` and the update `\phi`, and the layer index $k$; this wiki uses $g$ and $\psi$ and the layer index $l$, because `f` is the model's output function and `\phi` the activation in the wiki's notation, and the quote keeps the source's letters. Injectivity is the property that keeps distinct neighborhoods distinct: two different multisets of features get different representations, so no information is lost at the aggregation step. [[Countable input features]] is what makes injectivity the right criterion; for continuous features the source leaves the question open.

The condition says nothing about how many layers the network has; the result that uses it ([[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]]) also assumes a sufficient number of layers.
