---
type: result
summary: One-layer max-readout GNNs trained in the NTK regime on graphs whose max and min degree features span R to the fourth learn the max degree; the source reports that these networks also extrapolate to larger graphs.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2021how]]"
locator: "Theorem 3"
assumes: ["[[A one-layer graph neural network in the NTK regime with graph-level max pooling]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Training features whose degree products span R to the fourth]]", "[[Width to infinity with the sample size fixed]]"]
independent-of: [target]
shows: []
quantity: []
uses: []
models: []
architectures: ["[[Graph neural networks]]"]
about: ["[[Extrapolation of neural networks]]"]
supports: ["[[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]]"]
review: draft
---

Every node of every graph has the same feature. Let $\mu$ be the max degree of a graph and $\nu$ the min degree, and let the training set be $\{(G_i, \mu(G_i))\}_{i=1}^n$. If the features

$$\{(\mu(G_i), \nu(G_i), \mu(G_i) \cdot N^{\max}_i, \nu(G_i) \cdot N^{\min}_i)\}_{i=1}^n$$

span $\mathbb{R}^4$, where $N^{\max}_i$ and $N^{\min}_i$ are the numbers of nodes of $G_i$ that have max and min degree, then the [[A one-layer graph neural network in the NTK regime with graph-level max pooling|one-layer max-readout GNN]] trained on $\{(G_i, \mu(G_i))\}_{i=1}^n$ with the squared loss in the [[NTK parameterization|neural tangent kernel regime]] — width to infinity while the sample size stays fixed, trained by gradient flow on the squared loss — learns $\mu$.

> [!notation]
> - $\mu$ — the max degree of a graph, the target function.
> - $\nu$ — the min degree of a graph.
> - $G_i$ — the $i$-th training graph.
> - $N$ — the number of nodes of $G_i$ that have max degree ($N^{\max}_i$) or min degree ($N^{\min}_i$); the source writes it with a superscript.

```quote
Assume all nodes have the same feature. Let $g$ and $g^{\prime}$ be the max/min degree function, respectively. Let $\{(G_{i},g(G_{i})\}_{i=1}^{n}$ be the training set. If $\{(g(G_{i}),g^{\prime}(G_{i}),g(G_{i})\cdot N^{\max}_{i},g^{\prime}(G_{i})\cdot N^{\min}_{i})\}_{i=1}^{n}$ spans $\mathbb{R}^{4}$, where $N^{\max}_{i}$ and $N^{\min}_{i}$ are the number of nodes that have max/min degree on $G_{i}$, then one-layer max-readout GNNs trained on $\{(G_{i},g(G_{i})\}_{i=1}^{n}$ with squared loss in the NTK regime learn $g$.
```

## Proof

In the source, Appendix B.5: the proof analyzes the graph neural tangent kernel of the one-layer max-readout architecture, writes the minimum-norm interpolant in the kernel's feature space, and shows that the spanning condition makes the solution $\beta'_+ = 1$, $\beta_+ = \beta_- = \beta'_- = 0$ — which is exactly the max degree function — the one the kernel regression returns.

## Remarks

- The theorem is the source's proof that [[Encoding nonlinearity in the architecture or representation lets a neural network extrapolate]] holds on one task: the max function is encoded in the readout, so the MLP modules only need to learn a linear step.
- The spanning condition is violated when all training graphs have the same max or min degree, for example when they are drawn from path, regular, cycle or ladder families (Section 4.2).
- The theorem assumes identical node features; the source observes similar results with non-identical features in its experiments (Figure 16).
- The theorem itself says that the network learns the max degree; that it also extrapolates is what the source reports from its experiments, where the max-readout GNN trained on graphs with 20 to 30 nodes keeps a low error on test graphs with 50 to 100 nodes while the sum-readout one does not (Section 4.2 and Appendix C.5, Figure 6(a)).
- [[GNNs with sum-aggregation and sum-readout fail to extrapolate the max degree]] is the counterpart for the sum aggregation: it says the non-linearity must be encoded.