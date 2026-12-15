---
type: result
summary: Interpolating two aligned networks leaves a loss barrier that stays large for standard deep networks but is nearly zero on MNIST, from variance collapse of the interpolated network; rescaling the preactivations removes 60-100% of it.
rigor: empirical
provenance: published
source: "[[jordan2023repair]]"
locator: "Sections 3 and 5, Figures 2 and 4"
assumes: ["[[CIFAR-10]]", "[[ImageNet]]", "[[Stochastic gradient descent (definition)]]", "[[Independent random initializations]]", "[[Permutation alignment of two networks]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
unreported: [objective, regime]
about: ["[[Permutation symmetry and model merging]]"]
review: draft
---

Train two copies of a deep network independently by [[Stochastic gradient descent (definition)|SGD]] on the same data, from [[Independent random initializations|independent initializations]], and align the hidden units of one to the other by a [[Permutation alignment of two networks|permutation]]. Let $\theta_1$ and $\theta_2$ be the two networks and $\theta_3 = (1-\tau)\,\theta_1 + \tau\,\theta_2$ their interpolation at position $\tau$ along the straight line between them, $0 \le \tau \le 1$. Then the [[Loss barrier along a linear path|loss barrier]] between $\theta_1$ and $\theta_2$ stays large after the alignment for standard deep networks — ResNets on [[CIFAR-10]] and [[ImageNet]], and MLPs and VGG of more than a few layers — while on MNIST even networks of smaller width reach a nearly zero barrier (Figures 1 and 6): the interpolated network suffers variance collapse, the variance of its activations decaying with depth until the last layers are nearly constant (Figure 2). Rescaling the preactivations of the interpolated network so that the statistics of each channel match the interpolation of the endpoint statistics — the method the source calls REPAIR — removes 60-100% of the barrier across architecture families and tasks, including 74% for ResNet50 on [[ImageNet]] and 90% for ResNet18 on [[CIFAR-10]].

```quote
First, we observe that neuron alignment methods alone are insufficient to establish low-barrier linear connectivity between SGD solutions due to a phenomenon we call variance collapse: interpolated deep networks suffer a collapse in the variance of their activations, causing poor performance. [...] Next, we propose REPAIR (REnormalizing Permuted Activations for Interpolation Repair) which mitigates variance collapse by rescaling the preactivations of such interpolated networks.
```

> [!notation]
> - $\theta_1$, $\theta_2$ — the parameters of the two independently trained networks.
> - $\theta_3$ — the interpolated network at position $\tau$ along the straight line between them; the source writes it `$\theta_\alpha$` with `$\alpha$` the position.
> - $\tau$ — the position along the linear interpolation, from $0$ at the first network to $1$ at the second; the source writes it `$\alpha$`.

## Method

The source trains ResNet18, ResNet20, ResNet50, VGG11 and MLP models on CIFAR-10, ImageNet, MNIST, SVHN and FashionMNIST from independent initializations, aligns the hidden units of each pair by activation matching, and interpolates the weights at $\tau = 1/2$. It measures the variance of each layer's activations in the interpolated network relative to the endpoints (Figure 2), and the loss barrier before and after applying REPAIR, which rescales the preactivations of the interpolated network to match the endpoint statistics, in a closed-form approximate variant and a forward-pass exact variant using added BatchNorm layers (Section 4; the barriers are in Figures 1 (right), 4, 5 and 6, and Figure 3 shows the internal statistics that REPAIR restores).

## Remarks

- The source writes the two networks as `$\theta_1$`, `$\theta_2$`, the interpolated network as `$\theta_\alpha$`, the barrier as `$B$` and the activation variance as `$v$`; this note writes $\theta_1$, $\theta_2$, $\theta_3$ and the [[Loss barrier along a linear path|loss barrier]], and $\tau$ for the interpolation position, because `$B$` and `$v$` already have one meaning in the wiki and `$\alpha$` would collide with the wiki's scaling coefficients. The note's summary and statement name the settings in which the barrier stays large after alignment — standard ResNets on CIFAR-10 and ImageNet, deep MLPs and VGG — because the source picks up the observation that the barrier between aligned networks falls to nearly zero for very wide MLPs trained on MNIST (Section 3, from Entezari et al., 2021), and measures on MNIST that even networks of smaller width reach a nearly zero barrier (Section 5.3, Figure 6).
- The source reads its results as support for [[Most SGD solutions are linearly mode connected modulo permutation]]: "In so far as we establish low-barrier permuted interpolation for further scenarios, these results provide support for the conjecture of Entezari et al., (2021). On the other hand, to practically do so we needed to rescale the preactivations of the interpolated network, moving us out of the realm of strictly permuted linear interpolation" (Section 6). The conjecture says nothing about whether alignment alone suffices; the fact that the barrier stays large after alignment for standard deep networks is what the source studies, and whether that reads against taking permutation alignment as the whole story is the writer's reading, which the source's own caveat leaves open.
- The source explains the collapse by the statistics of aligned units: two aligned units have correlation about 0.4, so the variance of their midpoint is about 0.7 of the endpoint variance, and the effect compounds with depth (Section 3.2). This is a statistical calculation that the authors say cannot be rigorously extended to deeper layers.
- The barriers remain large for the hardest settings: ResNet50 on ImageNet has a 20.1% barrier after REPAIR, and the source suggests larger widths may be needed for difficult datasets (Section 5.2).
- The source notes that LayerNorm ResNets reach a relatively low barrier before REPAIR, which it reads as resolving the apparent contradiction between [[singh2020model]] and [[ainsworth2023git]] on zero-barrier connectivity of wide ResNets (Section 5.1).