---
type: definition
kind: object
summary: "A map that applies a linear layer, then the ReLU entrywise, then a second linear layer, with no biases."
axis: architecture
source: "[[scaman2018lipschitz]]"
locator: "Problem 1"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **two-layer bias-free ReLU network** is a map $f:\mathbb{R}^d\to\mathbb{R}^c$ of the form

$$f(x) = W^{(2)} \varphi\bigl(W^{(1)} x\bigr),$$

where $W^{(1)} \in \mathbb{R}^{m\times d}$ and $W^{(2)} \in \mathbb{R}^{c\times m}$ are weight matrices, $m$ is the hidden width, $c$ is the output dimension, and $\varphi$ is the [[ReLU|rectified linear activation]] applied entrywise, $\varphi(z)=\max\{0,z\}$. There are no bias terms. The first layer has width $m$ and the second layer has width $c$.

```quote
Input: Two matrices $M_{1}\in{\mathbb{R}}^{l\times n}$ and $M_{2}\in{\mathbb{R}}^{m\times l}$, and a constant $\ell\geq 0$. [...] Question: Let $f=M_{2}\circ\rho\circ M_{1}$ where $\rho(x)=\max\{0,x\}$ is the ReLU activation function. Is the Lipschitz constant $L(f)\leq\ell$ ?
```

> [!notation]
> - $c$ — the output dimension of the network; the source writes it $m$.
> - $M_1$, $M_2$ — the two weight matrices of the source's decision problem; this note writes them $W^{(1)}$ and $W^{(2)}$.

## Remarks

- The source writes the input dimension as $n$, the hidden width as $l$ and the output dimension as $m$; this note follows the wiki's notation, with input dimension $d$, hidden width $m$ and output dimension $c$.
- The source writes the activation as `\rho` and the Lipschitz constant as `L(f)`; this wiki writes the activation $\varphi$ and the Lipschitz constant as `\mathrm{Lip}(f)` (see [[Lipschitz constant]]).
- This is the two-layer case of the [[Bias-free fully connected ReLU network|bias-free fully connected ReLU network]], with arbitrary output dimension.
