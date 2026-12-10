---
type: result
kind: theorem
rigor: proved
provenance: published
source: "[[zeng2024expressive]]"
locator: "Theorem 3"
summary: A frozen ReLU network can be adapted by rank-r adapters to equal any target ReLU network of the same width and at most its depth, when r is at least the largest layer-wise rank gap over the layers used per target layer.
assumes: ["[[Rectified linear activation]]", "[[Target is a fully connected ReLU network]]", "[[Frozen network at least as deep as the target]]", "[[Bounded input set]]", "[[Non-singular weight matrices of the frozen and target networks]]"]
independent-of: [initialization, objective, algorithm]
quantity: ["[[Approximation error (definition)]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Low-rank adaptation]]"]
review: draft
---

Let a frozen fully connected network of depth $L$ and width $m$ apply the [[rectified linear activation]] in every layer, with weight matrices $W_1, \dots, W_L$ and biases $b_1, \dots, b_L$, and let the target be a [[Target is a fully connected ReLU network|fully connected ReLU network]] of depth $\bar L \le L$ and the same width $m$ ([[Frozen network at least as deep as the target]]). Partition the layers of the frozen network into $\bar L$ consecutive blocks $P_1, \dots, P_{\bar L}$ of $M = \lfloor L/\bar L \rfloor$ layers, the last block taking the remaining layers. Assume the [[Non-singular weight matrices of the frozen and target networks|non-singularity condition]] on the frozen weights and the layer-wise differences. If the adapter rank satisfies

$$r \ge \left\lceil \max_{i \in \{1, \dots, \bar L\}} \frac{\operatorname{rank}\left( W_i^\star - \prod_{l \in P_i} W_l \right)}{M} \right\rceil ,$$

then there exist adapters $\Delta W_l$ of rank at most $r$ on every weight matrix and bias vectors $\hat b_l$ such that the adapted network equals the target on every input $x$ in the [[Bounded input set|bounded input set]] $\mathcal{X}$.

```quote
Under Assumption 1, if LoRA-rank $R\geq\lceil\max_{i\in[{\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{L}}]}{\operatorname{rank}}({\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{}}_{i}-\prod_{l\in P^{\text{u}}_{i}}{\bm{W}}_{l})/{M}\rceil$, then there exists rank-$R$ or lower matrices ${\Delta{\bm{W}}}_{1},\ldots,{\Delta{\bm{W}}}_{L}\in{\mathbb{R}}^{D\times D}$ and bias vectors ${\widehat{{\bm{b}}}}_{1},\ldots,{\widehat{{\bm{b}}}}_{L}\in{\mathbb{R}}^{D}$ such that the low-rank adapted model $f$ can exactly approximate the target model ${\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{f}}$, i.e., $f({\bm{x}})={\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{f}}({\bm{x}})$, $\forall{\bm{x}}\in{\mathcal{X}}$.
```

> [!notation]
> - $\Delta W_l$ — the low-rank adapter added to the weight matrix of layer $l$.
> - $\hat b_l$ — the bias vector of layer $l$ after adaptation.

## Proof

The source proves it in Appendix E.2. Because the input set is bounded, the construction can, in each block, choose the biases of all but the block's last layer large enough that every rectified linear unit there is active on all of $\mathcal{X}$; the block's last rectified linear unit is kept and matched to the target's. It then applies the linear lemma inside each block: the difference of each block's product from the corresponding target weight matrix is approximated by its best rank-$rM$ approximation, which is split into one rank-$r$ adapter per layer of the block. The non-singularity condition lets each adapter be solved for.

## Remarks

- The paper writes the adapter rank as `R`, the width as `D`, the target depth as an overlined `L`, and the target weight matrix with an overline; this note writes the rank as $r$, the width as $m$ and the target weight matrix as $W_i^\star$.
- The theorem is about existence of adapters on a bounded input set, not about training: the paper says explicitly that it excludes optimization and generalization.
- The paper gives the case in which the weights of both networks are drawn independently from continuous distributions as Corollary 4: the non-singularity condition then holds with probability one, and a rank of $m/M$ suffices.
- The theorem adapts the biases as well as the adapters; the paper notes that Hu et al. also update biases.
