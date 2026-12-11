---
type: result
kind: lemma
rigor: proved
provenance: published
source: "[[zeng2024expressive]]"
locator: "Lemma 1"
summary: For a frozen deep linear network and a linear target, rank-r adapters achieve an error equal to the (rL+1)-th singular value of the difference of the maps, and represent the target exactly when r is at least its rank over the depth.
assumes: ["[[Deep linear network (definition)]]", "[[Noiseless linear target]]", "[[Non-singular weight matrices of the frozen and target networks]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
models: ["[[Deep linear network]]"]
about: ["[[Low-rank adaptation]]"]
review: draft
---

Let a [[deep linear network]] of depth $L$ and width $m$ have weight matrices $W_1, \dots, W_L$, no biases and the linear activation, and let the target be the linear map $x \mapsto \bar W x$ ([[Noiseless linear target]]). Write

$$E = \bar W - W_L \cdots W_1$$

for the difference between the target matrix and the product of the frozen matrices, and let $s_k(E)$ be the $k$-th largest singular value of $E$. Assume that the frozen weight matrices and the matrices $\prod_{l=1}^{L} W_l + \operatorname{LR}_k(E)$ are non-singular for every $k \le r(L-1)$ ([[Non-singular weight matrices of the frozen and target networks]]). Then the smallest operator-norm error achievable by rank-$r$ adapters $\Delta W_l$ on every layer is

$$\min_{\operatorname{rank}(\Delta W_l) \le r} \left\lVert \prod_{l=1}^{L}(W_l + \Delta W_l) - \bar W \right\rVert = s_{rL+1}(E) ,$$

and if $r \ge \lceil \operatorname{rank}(E)/L \rceil$, the adapted network equals the target for every input.

```quote
Define error matrix ${\bm{E}}:={\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{}}-\prod_{l=1}^{L}{\bm{W}}_{l}$, and denote its rank by ${R_{{\bm{E}}}}={\operatorname{rank}}({\bm{E}})$. For a given LoRA-rank $R\in[D]$, assume that all the weight matrices of the frozen model $({\bm{W}}_{l})_{l=1}^{L}$, and $\prod_{l=1}^{L}{\bm{W}}_{l}+{\operatorname{LR}}_{r}({\bm{E}})$ are non-singular for all $r\leq R(L-1)$. Then, we have the following:

$$\min_{{\Delta{\bm{W}}}_{l}:{\operatorname{rank}}({\Delta{\bm{W}}}_{l})\leq R}\left\lVert\textstyle\prod_{l=1}^{L}({\bm{W}}_{l}+{\Delta{\bm{W}}}_{l})-{\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{}}\right\rVert_{2}=\sigma_{RL+1}({\bm{E}}).$$

Thus, when $R\geq\lceil\frac{{R_{{\bm{E}}}}}{L}\rceil$, the optimal solution satisfies $\prod_{l=1}^{L}({\bm{W}}_{l}+{\Delta{\bm{W}}}_{l})={\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{}}$, implying $f={\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{f}}$.
```

> [!notation]
> - $\bar W$ — the matrix of the linear target: the map $x \mapsto \bar W x$ that the adapted network is to match.
> - $E$ — the difference between the target matrix and the product of the frozen weight matrices.
> - $s_k$ — the $k$-th largest singular value of a matrix.
> - $\operatorname{LR}_k$ — the best rank-$k$ approximation of a matrix.
> - $\Delta W_l$ — the low-rank adapter added to the weight matrix of layer $l$.

## Proof

The source proves it in Appendix D. The proof decomposes the difference between the adapted product and the frozen product into $L$ terms, one per layer, each of rank at most $r$, so the difference has rank at most $rL$; it then matches the product of the adapted matrices to the best rank-$rL$ approximation of $E$, which is the Eckart–Young–Mirsky approximation. The non-singularity condition is what lets each layer's adapter be solved for from the corresponding term.

## Remarks

- The paper writes the adapter rank as `R`, the frozen width as `D`, and the target matrix as an overlined `W`; this note writes the rank as $r$ and the target matrix as $\bar W$.
- The lemma is purely algebraic: it says which updates exist, not that training finds them, and it holds for every input distribution because it compares the two linear maps.
- The paper's Lemma 1 is the linear case of the construction it extends to ReLU networks; the paper reports that in its linear experiments the constructed adapters match the error of adapters found by gradient updates (Section 5).
