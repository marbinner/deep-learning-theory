---
type: result
summary: Under gradient flow from a small symmetric start, two linear attention heads trained on all relabellings of one search have a worst-case loss over all graphs with N vertices that falls as time to the power -(N-1)/N.
rigor: proved
kind: theorem
provenance: published
source: "[[ma2026transformers]]"
locator: "Theorem 4.2, proof in Appendix C"
assumes: ["[[Depth-first search on a directed graph as a token sequence]]", "[[Relabellings of one depth-first search on a star graph]]", "[[Two-head linear attention search layer on a fixed copy layer]]", "[[Small symmetric start that tells equal vertices from different ones]]", "[[Cross-entropy of the next token]]", "[[Exact gradients of the population loss on a sequence task]]", "[[Gradient flow (definition)]]", "[[Late training of the search layer at a fixed number of vertices]]"]
quantity: ["[[Worst-case loss of a depth-first search model]]"]
proof-uses: ["[[The relabelling-symmetric weights of the search layer are invariant under gradient flow]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]", "[[Specialization of attention heads]]", "[[Depth versus breadth of reasoning]]"]
review: draft
---

Train the four matrices of a [[Two-head linear attention search layer on a fixed copy layer|two-head search layer]] together, by [[Gradient flow (definition)|gradient flow]] with unit rate on the [[Exact gradients of the population loss on a sequence task|exact average]] of the [[Cross-entropy of the next token|next-token loss]], summed over the training moves of a search. The data are [[Relabellings of one depth-first search on a star graph|all relabellings of one depth-first search]] on a graph with $N\ge7$ vertices. Start at [[Small symmetric start that tells equal vertices from different ones|small symmetric weights with larger diagonal entries]]. Then the weights stay symmetric. Let $\kappa_{\mathrm{child}}(t)$ be the diagonal value of $A_{\mathrm{edge}}$, $\kappa_{\mathrm{seen}}(t)$ the off-diagonal value of $A_{\mathrm{seen}}$, and $\kappa_{\mathrm{arr}}(t)$ and $\kappa_{\mathrm{dep}}(t)$ the diagonal minus the off-diagonal value of $M_{\mathrm{arr}}$ and of $M_{\mathrm{dep}}$. As $t\to\infty$,

$$\kappa_{\mathrm{child}}(t),\,\kappa_{\mathrm{seen}}(t)=2\log t+O(1),\qquad \kappa_{\mathrm{arr}}(t)=\log t+O(1),\qquad \left|\kappa_{\mathrm{arr}}(t)-\kappa_{\mathrm{dep}}(t)\right|\le C .$$

There is a time $t_\star$ such that at all [[Late training of the search layer at a fixed number of vertices|later times]] $t\ge t_\star$ the [[Worst-case loss of a depth-first search model|worst-case loss]] over all graphs on $N$ vertices and all searches satisfies

$$\mathcal L_{\mathrm{worst}}(t)\le C\,t^{-(N-1)/N} .$$

The exponent cannot be improved. The constants, $t_\star$ included, depend only on $N$, on the number $D$ of children in the training graph and on the two starting values.

```quote
under gradient flow on Equation 13 with learning rate $\alpha$, the scalar parameters of Equation 15 satisfy, as $t\to\infty$, [...] $\displaystyle a_{2},b_{1}=2\log(\alpha t)+O(1),\qquad g_{1}-d_{1}=\log(\alpha t)+O(1),\qquad|g_{1}-d_{1}-g_{2}+d_{2}|\leq C,$ [...] $\displaystyle{\mathcal{L}}_{\text{gen}}\leq C_{N,K}\,(\alpha t)^{-\frac{N-1}{N}}.$ [...] The exponent $(N-1)/N$ in Equation 18 is sharp as $t\to\infty$.
```

> [!notation]
> - $\kappa_{\mathrm{child}}$ — the diagonal value of $A_{\mathrm{edge}}$: how strongly the forward head votes for a child of the current vertex.
> - $\kappa_{\mathrm{seen}}$ — the off-diagonal value of $A_{\mathrm{seen}}$: how strongly the forward head votes against a visited vertex.
> - $\kappa_{\mathrm{arr}}$ — diagonal minus off-diagonal value of $M_{\mathrm{arr}}$: how well the backtracking head tells the arrival at the current vertex from other steps.
> - $\kappa_{\mathrm{dep}}$ — the same for $M_{\mathrm{dep}}$ and the departures from the current vertex.
> - $C$ — a constant, not the same in both places.
> - $t_\star$ — a time after which the bound holds.

## Proof

Section 4 and Appendix C.

- **Eight numbers.** The start is symmetric, and [[The relabelling-symmetric weights of the search layer are invariant under gradient flow|symmetric weights stay symmetric]]. So the flow is one of eight numbers.
- **Then four.** After a first phase of length $N/(4(D+1))$, the flow of $\kappa_{\mathrm{child}}$, $\kappa_{\mathrm{seen}}$, $\kappa_{\mathrm{arr}}$ and $\kappa_{\mathrm{dep}}$ no longer depends on the other numbers. The ReLU enters through jumps in this flow, and the path can slide along a surface where it jumps. There, gradient flow means a solution in the sense of Filippov: the velocity is a weighted mean of those on the two sides.
- **The heads balance each other.** Bounds on the differences between the four numbers show that $2\kappa_{\mathrm{arr}}-\kappa_{\mathrm{child}}$ stays bounded. The forward signal therefore grows twice as fast as the backtracking signal, and the logarithmic rates follow.
- **From the four numbers to any graph.** At each step the scores of all vertices follow from the eight numbers. Most steps have a loss of order $1/t$. A step back to the root has a loss of order $t^{-(N-1)/N}$. It has the slowest rate because the training moves never go back to the root.

## Remarks

- **What is trained, from where, for how long.** Four matrices are trained together. The first layer, the value maps and the readout are fixed at the values of a construction that solves the task. The start lies in the symmetric set, with the diagonal of two of the matrices larger than the rest. The gradient is the exact average over all relabellings. The statement covers all late times, with a constant that is not given a value.
- **What it says about generalization.** One example and its relabellings are enough for every graph on the same $N$ vertices. The reason is the symmetric form of the weights: a head can only test whether two vertices are the same. Larger graphs are not covered, since the matrices have the size of the graph.
- **What it does not say.** The proof starts in the symmetric set, so it does not tell whether training from random weights would reach it. The roles of the two heads are given by the fixed value maps, so the theorem does not explain how heads divide the work.
- **The simulations agree.** For $N=16$ and $D=8$ the four numbers grow with the predicted slopes. The exponent of the loss of steps back to the root agrees with $(N-1)/N$ to within $3\times10^{-4}$ for six values of $N$ from 8 to 32 (Section 5). Within the simulated time the largest loss still comes from other steps, whose loss falls as $1/t$ with a large constant. These are moves to a new child from a vertex that also has an edge back to its stack parent. They are the last to become correct: from time $2\times10^4$ on, the most probable move is correct in all 64,325 test states (Appendix C.2).
- **Time.** The source has a learning rate `α` and states everything as a function of `αt`. This note sets it to one.
