---
type: assumption
axis: architecture
summary: The learner is a two-layer network whose number of neurons grows at most super-polynomially in the input dimension, as the target's depth fixes.
source: "[[allen2020backward]]"
locator: "Theorem H.6"
review: draft
---

The learner is a two-layer network with $r$ neurons, each of the form $a_i \, \varphi_i(\langle w_i, z(x) \rangle + b_i)$, where $z(x)$ is the input together with its centred square and $\varphi_i$ is a polynomial of degree at most $2^{L-1}$, and the number of neurons satisfies $r \le d^{2^{o(L)}}$ for a target of depth $L$.

```quote
#### Theorem H.6 .

For any two-layer neural network of form $h(x)=\sum_{i=1}^{r}a_{i}\widetilde{\sigma}_{i}(\langle w_{i},(x,S_{1}(x))+b_{i}\rangle)$, with $r\leq d^{2^{o(L)}}$ and each $\widetilde{\sigma}_{i}$ is any polynomial of maximum degree $2^{L-1}$, we have that

$\displaystyle\operatornamewithlimits{\mathbb{E}}_{x\sim\mathcal{N}(0,\mathbf{I})}(h(x)-G^{\star}(x))^{2}\geq\frac{\alpha_{L}^{2}}{2^{2^{O(L)}}}\kern 5.0pt.$
```

> [!notation]
> - $r$ — the number of neurons of the two-layer network.
> - $a_i$ — the output weight of unit $i$ of the two-layer network.
> - $z(x)$ — the input together with its centred square.

## Remarks

- The condition is on the width of the network and on the degree of its activations, not on how it is trained; the theorem that uses it is a lower bound for every network of this form, whatever the training rule.
- The source compares this with the positive result for a DenseNet, which needs only polynomially many neurons and time.
