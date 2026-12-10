---
type: result
summary: GIN's graph-level readout, summing node features and concatenating across layers, is injective on the multisets of features that GIN computes, so GIN separates every pair of graphs the WL test separates.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2018how]]"
locator: "Section 4.2, after Eq. (4.2)"
assumes: ["[[Countable input features]]", "[[Message-passing GNN]]"]
independent-of: [target, initialization, objective, algorithm, regime]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let GIN be the [[Message-passing GNN|GIN]] of [[GIN update is injective on node-neighborhood pairs]], with input features from a countable set, and let its graph-level readout sum the node features of each layer and concatenate the sums across all of the layers. This readout is injective on the multisets of node features that GIN computes, so GIN satisfies every condition of [[With injective aggregation and readout a GNN reaches the power of the Weisfeiler-Lehman test]] and separates every pair of graphs that the [[Weisfeiler-Leman test]] decides are non-isomorphic; the source states this as GIN "provably generaliz[ing] the WL test and the WL subtree kernel".

> [!notation]
> - $\mathcal{A}$ — the GNN, mapping graphs to embeddings.

```quote
By Theorem 3 and Corollary 6, if GIN replaces READOUT in Eq. 4.2 with summing all node features from the same iterations (we do not need an extra MLP before summation for the same reason as in Eq. 4.1), it provably generalizes the WL test and the WL subtree kernel.
```

## Proof

The source states this as a consequence of its Theorem 3 and Corollary 6 rather than as a separate proof. The update of [[GIN update is injective on node-neighborhood pairs]] is injective in the pair (node feature, neighbor multiset), so by induction on the layers the node features of GIN are an injective function of the WL labels at every layer; the sum over the nodes of one layer is then an injective function of the multiset of that layer's features (the sum of [[Sum aggregation represents injective functions over multisets]]), and concatenating across layers keeps the whole history of features, so the readout is injective on the multiset of final features that Theorem 3's condition (b) asks of.

## Remarks

The claim is about the architecture as described in the source: sum readout per layer, concatenated across layers. The experiments of the source use a mean readout on the social datasets instead of the sum, for better test performance (its Section 7), which is outside the theorem's conditions. The source does not quantify "a sufficient number of layers" here either; the number depends on the graphs to be separated.
