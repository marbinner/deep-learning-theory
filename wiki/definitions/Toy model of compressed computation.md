---
type: definition
kind: object
summary: A residual MLP with a fixed embedding, trained to compute more piecewise-linear functions of its features than it has neurons.
axis: architecture
source: "[[braun2025apd]]"
locator: "Section 3.2"
review: draft
---

The **toy model of compressed computation** is a residual network trained to compute more functions than it has neurons. Its input $x$ is a [[Sparse uniform feature inputs|sparse sum of uniform features]] on $[-1,1]$ with $N$ features; it is a [[Residual connection|residual network]] with a residual stream of width $d_{\mathrm{resid}}$, one MLP layer of width $m$ with weight matrices $W_{\mathrm{in}} \in \mathbb{R}^{m \times d_{\mathrm{resid}}}$ and $W_{\mathrm{out}} \in \mathbb{R}^{d_{\mathrm{resid}} \times m}$, a fixed random embedding matrix $E$ with unit-norm rows and a fixed unembedding $E^\top$, and $N$ labels $y_i = x_i + \varphi(x_i)$, where $\varphi$ is the ReLU activation. The model is trained to predict the labels with a mean squared error loss. In the source $N = 100$, $m = 50$ and $d_{\mathrm{resid}} = 1000$.

```quote
The target network is a residual MLP, consisting of a residual stream width of $d_{\rm resid}=1000$, a single MLP layer of width $d_{\rm mlp}=50$, a fixed, random embedding matrix with unit norm rows $W_{E}$, an unembedding matrix $W_{U}=W_{E}^{\top}$, and $100$ input features. [...] The labels we train the model to predict are produced by the function $y_{i}=x_{i}+\text{ReLU}(x_{i})$. Crucially, the task involves learning to compute more ReLU functions than the network has neurons.
```

> [!notation]
> - $N$ — the number of input features.
> - $d_{\mathrm{resid}}$ — the width of the residual stream.
> - $E$ — the embedding matrix: a fixed random matrix with unit-norm rows; its transpose $E^\top$ is the unembedding.

## Remarks

- The source writes the widths `d_{\rm resid}` and `d_{\rm mlp}` and the activation `\text{ReLU}`; here the activation is $\varphi$ and the MLP width is $m$.
- The label of feature $i$ is the piecewise-linear function $x_i + \varphi(x_i)$ with a kink at zero, so the model must compute $N$ distinct functions through $m < N$ neurons; the source calls the phenomenon compressed computation, says it is very similar to computation in superposition but could not conclusively establish that the two are distinct, and chose a separate term to avoid confusion (Section 3.2).
- [[braun2025apd]] extends the model to two layers, with the $m$ neurons split $25$ in each of the two MLPs, and calls it a toy model of cross-layer distributed representations; [[bushnaq2025spd]] add a three-block case with $51$ neurons over three MLPs and $102$ input features.