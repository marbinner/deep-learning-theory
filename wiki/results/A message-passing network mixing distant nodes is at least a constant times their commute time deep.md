---
type: result
summary: "For a message-passing network with bounded weights that produces the mixing a task requires, its number of layers is at least the commute time of the pair over four times a bound on the message function, plus a further term."
rigor: proved
kind: theorem
provenance: published
source: "[[digiovanni2024power]]"
locator: "Theorem 4.4"
assumes: ["[[Message-passing network with residual and aggregation weights]]", "[[Bounded weights and twice differentiable message function]]", "[[Simple non-bipartite graph]]"]
independent-of: [initialization, algorithm]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
supports: ["[[A topology-dependent distance threshold for message-passing networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Let a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] have graph shift operator $A = D^{-1/2} A_0 D^{-1/2}$, where $A_0$ is the adjacency matrix of $G$ and $D$ its degree matrix, and let it satisfy [[Bounded weights and twice differentiable message function]] with $c_{\mathrm{act}} = 1$, as the source takes it where it defines its over-squashing measure, and with the additional condition $\max\{\mathsf{w}, \omega_{\mathrm{r}}/\mathsf{w} + c_1 \gamma + c_2\} \le 1$, where $\gamma$ is the square root of the ratio of the largest to the smallest degree of $G$ and $c_1, c_2$ bound the message function as above. Let $v$ and $u$ be nodes of $G$ at distance $r$, let $\tau(v,u)$ be their [[commute time of a random walk]], and let a task require mixing at least $\mu_{\mathrm{req}}$ between the features of $v$ and $u$. If the network produces that mixing, then its number of layers $L$ satisfies

$$L \ge \frac{\tau(v,u)}{4 c_2} + \frac{\lvert E \rvert}{\sqrt{\operatorname{deg}_v \operatorname{deg}_u}} \left( \frac{\mu_{\mathrm{req}}}{\gamma \mu_{\mathrm{b}}} - \frac{1}{c_2} \left( \frac{\gamma + \lvert 1 - c_2 \lambda^\star \rvert^{r-1}}{\lambda_1} + \frac{2 c_{\mathrm{Hess}}}{\mu_{\mathrm{b}}} \right) \right),$$

where $\operatorname{deg}_v$ and $\operatorname{deg}_u$ are the degrees of the two nodes, $\mu_{\mathrm{b}} = 1 + 2 c_{\mathrm{Hess}} (1 + \gamma)$, $\lambda_1$ is the spectral gap of the normalized graph Laplacian $I - A$ and $\lvert 1 - c_2 \lambda^\star \rvert$ is the largest modulus of $1 - c_2 \lambda_\ell$ over the nonzero eigenvalues $\lambda_\ell$. In particular the depth grows with the commute time of the pair: if the depth fails to satisfy the bound, the MPNN cannot learn the functions whose mixing violates it (Corollary 4.5). For GCN the source has $c_2 = 1$ and a linear message function, so $c_{\mathrm{Hess}} = 0$ and $\mu_{\mathrm{b}} = 1$, and it reads the leading term as $m \gtrsim \tau(v,u)$ when the required mixing is large enough. On a [[Cut-edge|cut-edge]] the commute time of its endpoints is $2 \lvert E \rvert$, which the source reads as a depth of order $\lvert E \rvert$ to mix them.

> [!notation]
> - $D$ — the degree matrix of $G$, diagonal with the node degrees.
> - $r$ — the graph distance between two nodes of $G$.
> - $\gamma$ — the square root of the ratio of the largest to the smallest degree of $G$; the source writes it `\gamma:=\sqrt{d_{\mathrm{max}}/d_{\mathrm{min}}}`.
> - $\operatorname{deg}_v$ — the degree of node $v$ in $G$; the source writes the degree with a letter the wiki reserves for the input dimension, with a subscript, and there it is the degree of a node. The degree of $u$ is written the same way.
> - $\lambda_1$ — the spectral gap of the normalized graph Laplacian $I - A$.
> - $\mu_{\mathrm{req}}$ — the mixing the task requires between the two nodes; the source writes it `\mathsf{mix}_{y_{\mathsf{G}}}(v,u)`.
> - $\mu_{\mathrm{b}}$ — the constant $1 + 2 c_{\mathrm{Hess}} (1 + \gamma)$ of the bound.
> - $c_1$, $c_2$ — the bounds on the message function of the network; the source writes them `c_{1}` and `c_{2}`.
> - $\mathsf{w}$, $\omega_{\mathrm{r}}$ — the bounds on the operator norms of the aggregation and residual weight matrices of the layer, as in [[Bounded weights and twice differentiable message function]]; the source writes them upright and bold, the residual one as `\omega`.

The weight matrices of the layer are bounded as in [[Bounded weights and twice differentiable message function]], with the aggregation weight bounded by $\mathsf{w}$ and the residual weight by $\omega_{\mathrm{r}}$.

```quote
Consider an MPNN satisfying Theorem 3.2, with $\max\{\mathsf{w},\omega/\mathsf{w}+c_{1}\gamma+c_{2}\}\leq 1$, and $\bm{\mathsf{A}}=\bm{\mathsf{A}}_{\mathrm{sym}}$. If $\widetilde{\mathsf{OSQ}}_{v,u}(m,\mathsf{w})\cdot(\mathsf{mix}_{y_{\mathsf{G}}}(v,u))\leq 1$, i.e. the MPNN generates mixing $\mathsf{mix}_{y_{\mathsf{G}}}(v,u)$ among the features associated with nodes $v,u$, then the number of layers $m$ satisfies
$$m\geq\frac{\tau(v,u)}{4c_{2}}+\frac{\lvert\mathsf{E}\rvert}{\sqrt{d_{v}d_{u}}}\Big(\frac{\mathsf{mix}_{y_{\mathsf{G}}}(v,u)}{\gamma\mu}-\frac{1}{c_{2}}\Big(\frac{\gamma+|1-c_{2}\lambda^{\ast}|^{r-1}}{\lambda_{1}}+2\frac{c^{(2)}}{\mu}\Big)\Big),$$
where $r=d_{\mathsf{G}}(v,u)$, $\mu=1+2c^{(2)}(1+\gamma)$ and $|1-c_{2}\lambda^{\ast}|=\max_{0<\ell\leq n-1}|1-c_{2}\lambda_{\ell}|<1$.
```

## Proof

The source proves the theorem in Appendix D (D.3): it expands the bound of Theorem 3.2 into the sum over walks between the two nodes, bounds the walk terms by the spectral gap of the normalized Laplacian and by the degree ratio $\gamma$, and identifies the resulting geometric sums with the commute time through its relation to the effective resistance.

## Remarks

The source writes the number of layers as `m`, the width as `p`, the required mixing as `\mathsf{mix}_{y_{\mathsf{G}}}(v,u)` and the graph as `\mathsf{G}`; this note writes the depth $L$ and the required mixing $\mu_{\mathrm{req}}$. The bound is a necessary condition on the depth: it says what a network that produces the mixing must be, not that a network of that depth does produce it, and the second term changes sign with the required mixing, so the leading term alone is not a lower bound. The source says the lower bound "can translate into a practical impossibility statement" because the commute time can be of order $n^3$, and its Corollary 4.5 states the conditional form: if the depth $m$ fails to satisfy the bound, then the MPNN cannot learn functions with the required mixing. For any given maximal depth and any commute time, the source adds, one can name the classes of functions outside the hypothesis space of the MPNNs: those whose mixing violates the bound.

This supports the conjecture of [[A topology-dependent distance threshold for message-passing networks]], on this note's reading; the source never mentions that conjecture. The conjecture says that on a graph with bounds on width and Lipschitz regularity there is a distance beyond which no number of layers lets the class solve a task, and this bound shows a topology-dependent quantity — the commute time of the pair — that the depth must grow with, so that a bounded depth excludes the functions whose mixing violates it. The source notes that increasing the depth may cause vanishing-gradient issues ([[digiovanni2023oversquashing]]) and that over-squashing limits the expressive power of MPNNs with bounded depth. It does not resolve the conjecture: the conjecture names a distance threshold $\tilde r$ beyond which no depth helps, whereas this bound is stated through the commute time and gives a depth that grows with the graph rather than a fixed distance past which the class fails at every depth. The two agree that a topology-dependent obstruction limits the class; they differ in the quantity that measures it and in whether the limit is a distance or a growing depth.