---
type: result
summary: If the search layer starts with weights that treat all vertices alike, gradient flow on the loss averaged over all relabellings of the vertices keeps them so, and four large matrices reduce to eight numbers.
rigor: proved
kind: proposition
provenance: published
source: "[[ma2026transformers]]"
locator: "Proposition 4.1, proof in Appendix C.1"
assumes: ["[[Depth-first search on a directed graph as a token sequence]]", "[[Relabellings of one depth-first search on a star graph]]", "[[Two-head linear attention search layer on a fixed copy layer]]", "[[Start in the relabelling-symmetric weights of the search layer]]", "[[Cross-entropy of the next token]]", "[[Exact gradients of the population loss on a sequence task]]", "[[Gradient flow (definition)]]"]
independent-of: [regime]
uses: ["[[Relabelling-symmetric weights of the search layer]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Specialization of attention heads]]"]
review: draft
---

Train a [[Two-head linear attention search layer on a fixed copy layer|two-head search layer]] by [[Gradient flow (definition)|gradient flow]] on the [[Cross-entropy of the next token|next-token loss]], averaged [[Exact gradients of the population loss on a sequence task|exactly]] over [[Relabellings of one depth-first search on a star graph|all relabellings of one depth-first search]]. Let $\mathcal I_{\mathrm{sym}}$ be the set of [[Relabelling-symmetric weights of the search layer|relabelling-symmetric weights]], of dimension eight. If the weights start in $\mathcal I_{\mathrm{sym}}$, there is a solution of the gradient flow that stays in $\mathcal I_{\mathrm{sym}}$ at all times $t\ge0$. It is the only solution if the loss is differentiable along it. On $\mathcal I_{\mathrm{sym}}$ the averaged loss equals the loss on any single one of the relabelled examples.

```quote
Then ${\mathcal{F}}$ is invariant under the gradient flow of Equation 13: the generalized gradient of ${\mathcal{L}}_{\text{train}}$ lies in ${\mathcal{F}}$ at every point of ${\mathcal{F}}$, and the flow restricted to ${\mathcal{F}}$ is a solution of the full flow, unique whenever the loss is differentiable along it.
```

> [!notation]
> - $\mathcal I_{\mathrm{sym}}$ — the set of relabelling-symmetric weights of the search layer.

## Proof

Appendix C.1. Rename the vertices in the data, and permute the rows and columns of the four matrices in the same way. The loss on the example does not change. The training loss averages over all renamings, so it does not change if only the matrices are permuted. Its gradient at a point that no permutation changes is therefore not changed by a permutation either. The points with this property are the matrices with one value on the diagonal and one off it. Where the loss has a kink, the source uses the generalized gradient, and the average over the permutations plays the same part.

## Remarks

- **Invariant, not attracting.** The proposition concerns a start inside the set, with exact gradients, for all time. It does not say that training from outside approaches the set. What the source observes with sampled relabellings is in [[Training on sampled relabellings leaves the symmetric weights of the search layer and comes back]].
- **Exact training can stay where noisy training does not.** If all entries of all four matrices start equal and the slope of the ReLU at zero is set to zero, the backtracking head stays silent for ever in exact arithmetic. Round-off errors or sampled relabellings are enough to set it free (Appendix C.2, Figure 5). So a property that exact training keeps for ever need not survive a small error.
- **Kinks.** The clause on uniqueness needs a differentiable loss. In the simulations of the source, the path slides for a long time along a surface where the loss has a kink (Appendix C.2).
- The argument is the one behind [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]]: a symmetry of the data makes the weights with that symmetry an invariant set.
