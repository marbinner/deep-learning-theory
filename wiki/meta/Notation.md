---
type: meta
summary: The symbols used throughout the wiki.
---

Papers in this field use many conventions. Articles here translate results into the notation below, and say so when a cited paper writes them differently.

## Data and models

| Symbol | Meaning |
|---|---|
| $n$ | Number of training examples. |
| $d$ | Input dimension. |
| $p$ | Number of trainable parameters. |
| $N$ | Width of a hidden layer, or the number of features. |
| $L$ | Depth: the number of layers. |
| $x \in \mathbb{R}^d$, $y$ | An input and its label. |
| $X \in \mathbb{R}^{n \times d}$ | The matrix whose rows are the training inputs. |
| $\theta$ | All trainable parameters. |
| $W_\ell$ | The weight matrix of layer $\ell$. |
| $f(x; \theta)$ | The network's output on input $x$. |
| $\varphi$ | The activation function. |

## Training

| Symbol | Meaning |
|---|---|
| $\ell(\hat y, y)$ | The loss on one example. |
| $\mathcal{L}(\theta)$ | The training loss: the average of $\ell$ over the training set. |
| $R$ | The risk: the expected loss on new data. |
| $\eta$ | The learning rate. |
| $B$ | The batch size. |
| $\lambda$ | The strength of ridge regularization or weight decay. |
| $t$ | Training time: steps, or continuous time under gradient flow. |
| $H = \nabla^2_\theta \mathcal{L}$ | The Hessian of the training loss. Its largest eigenvalue is the sharpness. |

## Asymptotics and kernels

| Symbol | Meaning |
|---|---|
| $\gamma = p/n$ | The ratio of parameters to samples. |
| $\sigma^2$ | The variance of label noise. |
| $K(x, x')$ | A kernel. |
| $\Theta(x, x')$ | The neural tangent kernel. |
| $\mathbb{E}$, $\mathbb{P}$ | Expectation and probability. |
| $\lVert \cdot \rVert$ | The Euclidean norm of a vector, and the operator norm of a matrix, unless another norm is indicated. |
