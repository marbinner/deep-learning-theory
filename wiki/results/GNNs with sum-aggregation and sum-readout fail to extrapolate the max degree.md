---
type: result
summary: GNNs with sum-aggregation, and a two-layer overparameterized ReLU readout in the NTK regime, do not extrapolate the max degree, because the max function is not a composition of piece-wise linear functions.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2021how]]"
locator: "Corollary 1"
assumes: ["[[Message-passing GNN]]", "[[Squared loss]]", "[[The graph-level readout is a two-layer overparameterized ReLU MLP in the NTK regime]]", "[[Width to infinity with the sample size fixed]]"]
independent-of: [data, target, algorithm]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
review: draft
---

A [[Message-passing GNN|message-passing]] GNN with sum-aggregation and sum-readout, whose graph-level readout is a two-layer overparameterized ReLU MLP trained in the [[NTK parameterization|neural tangent kernel regime]] — width to infinity while the sample size stays fixed, trained by gradient flow on the squared loss — does not extrapolate the max degree: to compute the target it would have to simulate $h_G = \max_{u \in G} \sum_{v \in N_G(u)} 1$, and the max function is not a composition of piece-wise linear functions, so the readout MLP would have to learn a function that is not piece-wise linear outside the training data range, which [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] says it cannot do.

> [!notation]
> - $G$ — the input graph.
> - $u$, $v$ — nodes of the input graph, as [[Message-passing GNN]] declares them.
> - $N_G(u)$ — the set of nodes adjacent to $u$.
> - $h_G$ — the output of the network on the graph $G$; the sum counts the neighbours $v$ of $u$.

```quote
GNNs with sum-aggregation and sum-readout do not extrapolate well in Max Degree.
```

## Proof

In the source, Appendix B.4: to extrapolate the max degree the readout MLP $\text{MLP}^{(K+1)}$ must compute a max over nodes, which is not a composition of piece-wise linear functions; the source assumes the readout is a two-layer overparameterized MLP, and [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] says such a module converges to a linear function along every ray from the origin, so there are always domains where the GNN cannot learn the target.

## Remarks

- The corollary is the negative half of the source's argument for [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]: the sum aggregation leaves the non-linearity to the MLP modules, and they cannot learn it outside the training support.
- The proof assumes the readout MLP is a two-layer overparameterized MLP, as [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] requires; the source notes the result extends to more layers.
- The experiments of the source confirm it: sum-readout GNNs fail to extrapolate the max degree while max-readout ones succeed (Figure 6(a), Figure 17).