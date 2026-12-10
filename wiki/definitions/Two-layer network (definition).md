---
type: definition
kind: object
aliases: [Two-layer neural network, One-hidden-layer network]
summary: A network with one hidden layer whose output is the average of the outputs of its units, each unit one activation of one linear function of the input.
axis: architecture
source: "[[mei2018mean]]"
locator: "Section 1, Eqs. (1) and (2)"
models: ["[[Two-layer network]]"]
review: draft
---

A **two-layer network** of width $m$ gives an input $x \in \mathbb{R}^d$ the output

$$f_m(x;\theta)=\frac{1}{m}\sum_{j=1}^{m}\upsilon(x;\theta_j),$$

where unit $j$ outputs $\upsilon(x;\theta_j)$ and $\theta_j$ collects the parameters of that one unit. When every unit has the shape

$$\upsilon(x;\theta_j)=a_j\,\varphi(w_j^\top x+b_j),$$

with an activation $\varphi$ applied to one linear function of the input, the network is the one this wiki means by that name; the case it states most often is the [[Two-layer ReLU network (definition)|two-layer ReLU network]], whose $\varphi$ is the positive part of its argument.

> [!notation]
> - $\upsilon(x;\theta)$ — the output of one neuron with parameters $\theta$ on input $x$.
> - $a_j$ — the second-layer weight of unit $j$.


```quote
In a two-layers neural network, this dependence is modeled as

$$\hat{y}({\bm{x}};{\bm{\theta}})=\frac{1}{N}\sum_{i=1}^{N}\sigma_{*}({\bm{x}};{\bm{\theta}}_{i})\,.$$

Here $N$ is the number of hidden units (neurons), $\sigma_{*}:{\mathbb{R}}^{d}\times{\mathbb{R}}^{D}\to{\mathbb{R}}$ is an activation function, and ${\bm{\theta}}_{i}\in{\mathbb{R}}^{D}$ are parameters, which we collectively denote by ${\bm{\theta}}=({\bm{\theta}}_{1},\dots,{\bm{\theta}}_{N})$. The factor $(1/N)$ is introduced for convenience and can be eliminated by redefining the activation. Often ${\bm{\theta}}_{i}=(a_{i},b_{i},{\bm{w}}_{i})$ and

$$\sigma_{*}({\bm{x}};{\bm{\theta}}_{i})=a_{i}\,\sigma(\langle{\bm{w}}_{i},{\bm{x}}\rangle+b_{i})\,,$$

for some $\sigma:{\mathbb{R}}\to{\mathbb{R}}$.
```

## Remarks

- The definition fixes the class of functions, not the training. Which layer is trained, from which initialization and under which scaling a result says separately: [[Two-layer ReLU network in the lazy regime]] and [[Gaussian first layer with a fixed second layer of random signs]] are conditions of that kind, and [[Mean-field limit (definition)]] is a limit of it.
- The $1/m$ is a convention about the scale of the output, and it can be undone by rescaling the activation, as the source says. [[rotskoff2022trainability]] and [[sirignano2020mean]] use the same average; [[basri2019convergence]] and [[cao2021understanding]] instead put $1/\sqrt m$ in front of the sum and give the second layer the matching factor $\sqrt m$, an output coefficient or a width factor. Where the scaling decides what a result says, a result names the convention it uses; [[chizat2019lazy]], Section 1.2, shows that it does.
- A unit may hold more than the weights of one hidden neuron. In [[Mean-field limit (definition)]] the parameter $\theta$ is the whole parameter of a unit, its output weight and its offset as well, so that a distribution over parameters describes the network as a whole.
- The activation is a choice, and not always the ReLU: [[sirignano2020mean]] assume a bounded activation with bounded first two derivatives, [[rotskoff2022trainability]] take a unit whose non-linearity is a scalar function of one linear function of the input, a sigmoid or a rectified linear unit, and [[mei2018mean]] take a bounded monotone one in their examples.
- Two model systems that this hub plans next to it are this network with a part of it held fixed: in the [[random features model]] the first layer is frozen at its random initialization and only the readout is trained, and in the [[Committee machine]] the second layer is fixed.
