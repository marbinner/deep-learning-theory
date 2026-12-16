---
type: assumption
axis: objective
summary: The objective is squared reconstruction error with no l1 penalty, with symmetric noise added independently to each hidden unit on every run.
source: "[[lecomte2023causes]]"
locator: "Sections 3.1 and 3.2"
review: draft
---

For the [[Shallow tied-weight autoencoder with ReLU output and no biases|shallow tied-weight autoencoder]], the training objective is the squared reconstruction error $\mathcal{L} = \lVert y - x \rVert^2$ with the $\ell_1$ penalty removed. On each run, noise $\xi \in \mathbb{R}^m$ is added to the hidden layer, so that the output is $y = \varphi(A(A^\top x + \xi))$, and each coordinate $\xi_j$ is drawn independently from the same distribution $\mathcal{Q}$, symmetric around zero, with variance and fourth central moment.

```quote
We will consider a model that’s identical to the previous one except that:
[...]
the loss no longer contains the $l_{1}$ regularization term $\lambda\sum_{i}\mathopen{}\left\lVert W_{i}\vphantom{f}\right\rVert_{1}$;
[...]
every time the auto-encoder is run, noise from some noise distribution $\mathcal{D}$ is added to each neuron in the hidden layer.
[...]
That is, the output is computed as $y\coloneqq\ReLU\mathopen{}\left(W\mathopen{}\left(W^{\mathsf{T}}x+\xi\right)\right)$ for $\xi\in\mathbb{R}^{m}$, where each coordinate $\xi_{j}$ is independently drawn from $\mathcal{D}$, and the loss for each input $x$ is defined as
$$\mathcal{L}\coloneqq\mathopen{}\left\lVert y-x\vphantom{f}\right\rVert^{2}=\mathopen{}\left\lVert\ReLU\mathopen{}\left(W\mathopen{}\left(W^{\mathsf{T}}x+\xi\right)\right)-x\vphantom{f}\right\rVert^{2}.$$
[...]
Throughout, we will assume that the noise distribution $\mathcal{D}$ is symmetric around $0$, has variance $\sigma^{2}$, and fourth central moment $\mu_{4}$.
```

> [!notation]
> - $\xi$ — the noise vector added to the hidden layer, in $\mathbb{R}^m$.
> - $\mathcal{Q}$ — the distribution of the noise added to the hidden layer; the source writes it `\mathcal{D}`.

## Remarks

The source writes `W` for the weight matrix, which this note writes $A$, and writes the noise distribution as $\mathcal{D}$; this note writes $\mathcal{Q}$ because $\mathcal{D}$ is the data distribution in the wiki's notation. The source states that the distribution has variance `\sigma^2` and fourth central moment `\mu_4`.
