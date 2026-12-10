---
type: result
summary: For random data the number of parameters N* at which training stops fitting all the data is consistent with growing linearly with P at long learning times, and its location does not appear to depend on the depth or on the input dimension.
rigor: empirical
provenance: published
source: "[[geiger2019jamming]]"
locator: "Section IV, Figure 5"
assumes: ["[[Hinge loss]]", "[[Inputs uniform on the sphere]]", "[[Proper initialization leads to zero loss]]", "[[Output sensitive to every weight]]"]
unreported: []
shows: []
quantity: ["[[Number of parameters needed to fit the data]]"]
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the training inputs be [[Inputs uniform on the sphere|uniform on the sphere]] of radius $\sqrt d$, the labels random $\pm 1$, and the network a fully connected network with [[Hinge loss]] trained by gradient descent from a [[Proper initialization leads to zero loss|proper initialization]], with an output [[Output sensitive to every weight|sensitive to every weight]]. **The number of parameters $N^\star$ at which the training loss stops reaching zero is consistent with growing linearly with the number of examples $P$ at long learning times, and its location $P/N^\star$ does not appear to depend on the depth $L$ or on the input dimension $d$.** The same independence of depth holds for the MNIST data, where $N^\star$ is smaller than for random data.

```quote
We begin the numerical study of the transition between the overparametrized and underparametrized regime in the case of random data, taken to lie on the $d$-dimensional hyper-sphere of radius $\sqrt{d}$, ${\bf x}_{\mu}\in{\cal S}^{d}$ with random label $y_{\mu}=\pm 1$. [...] We proceed as follows: we build a network with a number of weights $N$ large enough for it to be able to fit the whole dataset without errors. Next, we reduce the number of weights by decreasing the width $h$ while keeping the depth $L$ fixed, until the network cannot correctly classify all the data anymore within the chosen learning time. We denote this transition point $N^{*}$.
```

> [!notation]
> - $N$ — the number of parameters of the network, or of its effective degrees of freedom when the two differ.
> - $P$ — the number of training examples.
> - $N^\star$ — the number of parameters at which the loss obtained after training approaches zero as $N$ is increased: the location of the transition; for smaller $N$ the loss stalls at a positive value.
> - $c$ — an index: the number of directions in parameter space along which the loss has a cusp is $N_c$.
> - $h$ — the width: the number of neurons in each hidden layer.

## Method

The source reduces the width of a network large enough to fit the data, at fixed depth, until the network cannot classify all the data within the chosen learning time; it denotes this transition point $N^\star$. Figure 5 shows $N^\star$ against $P$ for several depths and input dimensions, with the cross-entropy loss in panels (a) and (b) and the hinge loss in panel (c); the points lie below the theoretical upper bound $P/N^\star = 1/2 - N_c/N$, which the source derives for the hinge loss, and show little dependence on $L$ or $d$.

## Remarks

The location of the transition depends mildly on the dynamics, as the critical density of the jamming of repulsive particles does. For the MNIST data the transition sits at a smaller $N^\star$ than for random data, a difference that grows with $P$; the source leaves open whether $N^\star$ scales sub-linearly or stays finite as $P \to \infty$ for structured data.
