---
type: assumption
summary: The network is replaced by a reduction image with few distinct weights, its paths are equally likely to be active, and each ordered tuple of distinct weights appears about equally often.
axis: architecture
source: "[[choromanska2015loss]]"
locator: "Section 3.3, \"Paths\", \"Redundancy in network parametrization\" and \"Uniformity\""
review: draft
---

Three things are assumed of the parameterization of the network. First, it is replaced by a **reduction image** with the same graph of connections and $s\le N$ distinct weights, which classifies at most a share of the data differently from the network. Second, each path is equally likely to be active, so that the activations are Bernoulli variables with the same probability of success, and the activations are independent of the inputs; averaging over which units are on then multiplies every term of the output by that probability. Third, the distinct weights are spread evenly: there is a constant $c\ge 1$ such that every ordered tuple of $D$ of them appears in the sum a number of times between $\frac{1}{c}\frac{\Psi}{s^{D}}$ and $c\frac{\Psi}{s^{D}}$, where $\Psi$ is the number of paths and $D$ the depth.

```quote
We assume that unique weights are close to being evenly distributed on the graph of connections of network $\mathcal{M}$. We call this assumption a uniformity assumption. Thus this assumption implies that for all $(i_{1},i_{2},\dots,i_{H}):i_{1},i_{2},\dots,i_{H}\in\{1,2,\dots,s\}$ there exists a positive constant $c\geq 1$ such that the following holds

$$\frac{1}{c}\cdot\frac{\Psi}{s^{H}}\leq t_{i_{1},i_{2},\dots,i_{H}}\leq c\cdot\frac{\Psi}{s^{H}}.$$
```

> [!notation]
> - $N$ — the total number of parameters of the network.
> - $\Psi$ — the number of paths from the inputs to the output of the network.
> - $s$ — the number of distinct weights of the reduction image of the network.
> - $D$ — the order of the spin glass: the number of spins in one interaction, which is the degree of the Hamiltonian in the entries of $w$.
> - $c$ — the constant by which the number of times a tuple of weights appears is bounded away from its mean.

## Remarks

- The source writes the depth `H`, the number of distinct weights `s`, the number of paths `Ψ` and the share of the data classified differently `ϵ`; this wiki writes $D$ for the depth and gives the share no letter.
- The source proves that the reduction image keeps the predictions: the correlation of the signs of the outputs of the image and of the network is bounded below in terms of the share of the data on which they differ (Theorem 3.2), and the uniform image has correlation at least $1/c^{2}$ with the image (Theorem 3.3). Those two theorems say how much the replacement changes the predictions, and they are the quantitative content of the assumption.
- The three clauses are one condition because the source uses them together and no statement separates them: it replaces the network by the uniform image of a reduction image, with the paths equally likely to be active, and reads the loss off that.
