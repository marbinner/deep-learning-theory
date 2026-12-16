---
type: assumption
summary: A message-passing neural network with mean aggregation, whose message and update functions are uniformly Lipschitz and uniformly bounded at the origin.
axis: architecture
source: "[[maskey2022generalization]]"
locator: "Definitions 2.1--2.2 and Section 3"
review: draft
---

A **mean-aggregation message-passing neural network** of depth $L$ is a message-passing architecture with message functions $\Phi^{(l)}$ and update functions $\Psi^{(l)}$ for $l=1,\dots,L$. On a weighted graph $G$ with $N$ nodes, node $v$ and weighted degree $\deg_G(v)=\sum_{u}A_{vu}$, its node features evolve by

$$a_v^{(l)}=\frac{1}{\deg_G(v)}\sum_{u\in N_G(v)} A_{vu}\,\Phi^{(l)}\big(h_v^{(l-1)},h_u^{(l-1)}\big),\qquad h_v^{(l)}=\Psi^{(l)}\big(h_v^{(l-1)},a_v^{(l)}\big),$$

with $h_v^{(0)}$ the input node feature, and its pooled graph output is the average of the final node features over the $N$ nodes. The class $\operatorname{Lip}_{\Lambda,C_{\mathrm{bias}}}$ consists of those networks for which every $\Phi^{(l)}$ and $\Psi^{(l)}$ is $\Lambda$-Lipschitz in the $L^\infty$ norm and satisfies $\lVert\Phi^{(l)}(0,0)\rVert_\infty\le C_{\mathrm{bias}}$ and $\lVert\Psi^{(l)}(0,0)\rVert_\infty\le C_{\mathrm{bias}}$.

```quote
Let $T\in\mathbb{N}$ denote the number of layers. For $t=1,\ldots,T$, let $\Phi^{(t)}:\mathbb{R}^{2F_{t-1}}\to\mathbb{R}^{H_{t-1}}$ and $\Psi^{(t)}:\mathbb{R}^{F_{t-1}+H_{t-1}}\to\mathbb{R}^{F_{t}}$ be functions that we call the message and update functions, where $F_{t}\in\mathbb{N}$ is called the feature dimension of layer $t$.
The corresponding message passing neural network (MPNN)
$\Theta$ is defined to be the sequence

$$\Theta=((\Phi^{(t)})_{t=1}^{T},(\Psi^{(t)})_{t=1}^{T}).$$

[...]

In a MPNNs, messages are sent between nodes and aggregated. An aggregation scheme is a permutation invariant function that takes the collection of features in the edges of each node and computes a new nodes feature. In this paper, we consider MPNNs with mean aggregation.
[...]
where $\mathbf{f}^{(t)}\in\mathbb{R}^{N\times F_{t}}$ are defined sequentially by

$\displaystyle\mathbf{m}_{i}^{(t)}:=\frac{1}{\mathrm{d}_{i}}\sum_{j=1}^{N}w_{i,j}\Phi^{(t)}(\mathbf{f}_{i}^{(t-1)},\mathbf{f}_{j}^{(t-1)})$

$\displaystyle\mathbf{f}_{i}^{(t)}:=\Psi^{(t)}(\mathbf{f}_{i}^{(t-1)},\mathbf{m}_{i}^{(t)}),$

for every $i\in V$.
We call $\Theta_{G}:=\Theta_{G}^{(T)}$ a message passing graph neural network (gMPNN).
[...]
We consider the following class of MPNNs

$\displaystyle\mathrm{Lip}_{L,B}:=$

$\displaystyle\Big\{\Theta=\big((\Phi^{(l)})_{l=1}^{T},(\Psi^{(l)})_{l=1}^{T}\big)\;\Big|\;\forall l=1,\ldots,T,\ \ \Phi^{(l)}:\mathbb{R}^{F_{l}}\to\mathbb{R}^{H_{l}}{\rm\ and\ }\Psi^{(l)}:\mathbb{R}^{F_{l}+H_{l}}\to\mathbb{R}^{F_{l+1}}$

$\displaystyle\text{ satisfy \ }L_{\Phi^{(l)}},L_{\Psi^{(l)}}\leq L\text{ and }\|\Phi^{(l)}(0,0)\|_{\infty},\|\Psi^{(l)}(0,0)\|_{\infty}\leq B\Big\}.$
```

> [!notation]
> - $\Phi^{(l)}$, $\Psi^{(l)}$ — the message and update functions of layer $l$.
> - $G$ — the input graph.
> - $N$ — the number of nodes of $G$; $N_G(v)$ denotes the neighbor set of node $v$, and the weighted degree of $v$ is written $\deg_G(v)$.
> - $v$, $u$ — nodes of $G$; $u$ runs over the neighbors of $v$.
> - $A_{vu}$ — the weight of the edge between nodes $v$ and $u$; the source writes it `$w_{i,j}$`.
> - $h_v^{(l)}$ — the feature vector of node $v$ after layer $l$; the source writes the graph signal as `$\mathbf{f}$`.
> - $a_v^{(l)}$ — the mean-aggregated message at node $v$ in layer $l$; the source writes it `$\mathbf{m}_{i}^{(t)}$`.
> - $\Lambda$ — the uniform bound on the Lipschitz constants of all message and update functions; the source writes it `L`, which this wiki uses for depth.
> - $C_{\mathrm{bias}}$ — the uniform bound on the infinity norm of $\Phi^{(l)}(0,0)$ and $\Psi^{(l)}(0,0)$; the source writes it `B`, which this wiki uses for the batch size.
> - $\operatorname{Lip}_{\Lambda,C_{\mathrm{bias}}}$ — the class of mean-aggregation networks of depth $L$ satisfying the Lipschitz and origin bounds above; the source writes it `$\mathrm{Lip}_{L,B}$`.

## Remarks

The source writes the depth as `T`, the whole network as `\Theta`, the Lipschitz bound as `L` and the origin bound as `B`; this note writes $L$, $\Lambda$ and $C_{\mathrm{bias}}$ for the wiki's depth, Lipschitz and bias-style bounds and reserves $\Theta$ for the neural tangent kernel. The uniform pooling output is the average of the final node features over the nodes, as in the pooled output of Theorem 3.3 of the source.
