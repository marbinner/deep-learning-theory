---
type: definition
kind: procedure
family: regularizer
summary: "A data augmentation that replaces a rectangular region of one training image with the same region of another and mixes the two labels in proportion to the area of the region."
axis: [data, target]
source: "[[yun2019cutmix]]"
locator: "Section 3.1, Equations (1) and (2)"
penalizes: "The training images and their labels: a rectangular region of one image is replaced by the same region of another, and the labels are mixed in proportion to the area of the region."
stochastic: yes
review: draft
---

**CutMix** is a data augmentation for image classification that replaces a rectangular region of one training image with the same region of a second image and mixes the two labels in proportion to the area of the region. Let $x$ and $x'$ be two training images of the same size with labels $y$ and $y'$, and let $M$ be a binary mask with one entry for each pixel of an image, which is $0$ on the rectangular region taken from $x'$ and $1$ elsewhere. The mixed sample is

$$\tilde x = M \odot x + (1-M)\odot x', \qquad \tilde y = r\,y + (1-r)\,y' ,$$

where $\odot$ is element-wise multiplication and $r$ is the fraction of the image, and of the label, taken from $x$. The ratio is drawn from a beta distribution, $r \sim \mathrm{Beta}(\alpha,\alpha)$, and the rectangle is drawn by choosing its centre uniformly over the image and its sides as $\sqrt{1-r}$ times the width and the height of the image, so that it covers the fraction $1-r$ of the image. In all experiments of the source $\alpha = 1$, so that $r$ is drawn from the uniform distribution on $(0,1)$; the ablation on CIFAR-100 varies $\alpha$ over $\{0.1, 0.25, 0.5, 1.0, 2.0, 4.0\}$ (Sections 3.1 and 4.1.3).

```quote
Let $x\in\mathbb{R}^{W\times H\times C}$ and $y$ denote a training image and its label, respectively.
The goal of CutMix is to generate a new training sample $(\tilde{x},\tilde{y})$ by combining two training samples $(x_{A},y_{A})$ and $(x_{B},y_{B})$.
The generated training sample $(\tilde{x},\tilde{y})$ is used to train the model with its original loss function.
We define the combining operation as

$$\begin{split}\tilde{x}&=\mathbf{M}\odot x_{A}+(\mathbf{1}-\mathbf{M})\odot x_{B}\\
\tilde{y}&=\lambda y_{A}+(1-\lambda)y_{B},\\
\end{split}$$

(1)

where $\mathbf{M}\in\{0,1\}^{W\times H}$ denotes a binary mask indicating where to drop out and fill in from two images, $\mathbf{1}$ is a binary mask filled with ones, and $\odot$ is element-wise multiplication.
Like Mixup [48], the combination ratio $\lambda$ between two data points is sampled from the beta distribution $\text{Beta}(\alpha,\alpha)$.
In our all experiments, we set $\alpha$ to $1$, that is $\lambda$ is sampled from the uniform distribution $(0,1)$.
Note that the major difference is that CutMix replaces an image region with a patch from another training image and generates more locally natural image than Mixup does.
```

> [!notation]
> - $\tilde x$ — the mixed image.
> - $\tilde y$ — the mixed label.
> - $M$ — the binary mask of the mixed image: $0$ on the rectangular region taken from $x'$ and $1$ elsewhere.
> - $r$ — the mixing ratio: the fraction of the image, and of the label, taken from $x$; the source writes it `λ`.
> - $\alpha$ — the parameter of the beta distribution from which the mixing ratio is drawn.
> - $\mathrm{Beta}(\alpha,\alpha)$ — the beta distribution on the interval from $0$ to $1$ with both parameters equal to $\alpha$.

## Remarks

- The source writes the two images as `x_A` and `x_B` and the mixing ratio as `λ`; this note writes $x$ and $x'$ for the images, and $r$ for the ratio, because $\lambda$ is the wiki's symbol for the strength of a penalty.
- The source's code clips the rectangle to the image and then sets the mixing ratio to one minus the fraction of the image actually pasted, to adjust lambda to the exact area ratio, so that the label mixture matches the image (Appendix A, Algorithm A1).
- The source groups the regional dropout of [[Cutout]] and [[Random erasing]] together: deleted regions of that family are usually zeroed out or filled with random noise, which reduces the proportion of informative pixels on training images, while CutMix fills the region with a patch from another image and so keeps the regularization effect of regional dropout (Sections 1 and 2). It mixes the labels as [[Mixup]] does, which mixes two samples by interpolating both the image and the labels (Sections 1 and 2).
- The source also applies the operation at a randomly chosen layer per minibatch, which it calls feature-level augmentation, or Feature CutMix (Section 4.1.1).
