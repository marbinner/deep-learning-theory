---
type: definition
kind: procedure
family: regularizer
aliases: [Cutout regularization]
summary: A regularizer that zeroes a fixed-size square region of each input image, at a randomly drawn location, during every epoch of training.
axis: objective
source: "[[devries2018improved]]"
locator: "Section 3.2, Implementation Details"
penalizes: The input images, by zeroing a random square region of each during training.
stochastic: yes
review: draft
---

**Cutout** is a [[Augmentation distribution|data augmentation]] of images that zeroes a fixed-size square region of each training image, at a location drawn at random, during training. For a training input $x$ in $\mathbb{R}^d$ and a square of side $c$, cutout draws a location for the square and zeroes every entry of the input that the square covers, whether or not the square falls inside the image borders:

$$\hat{x} = (1 - \mu) \odot x, \qquad \mu_i = \mathbf{1}\{i \text{ lies in the square}\},$$

where $\odot$ is the entrywise product and the indicator is one exactly at the entries the square covers, so the masked input $\hat{x}$ zeroes every entry the square covers and keeps the rest. At test time the original images are used, with no rescaling of the parameters. The source asks that the dataset be normalized about zero for best performance, so that the modified images will not have a large effect on the expected batch statistics. In the experiments of [[devries2018improved]] the region is square and its side is a hyperparameter, tuned by grid search over a validation split for each dataset.

```quote
To implement cutout, we simply apply a fixed-size zero-mask to a random location of each input image during each epoch of training, as shown in Figure 1. Unlike dropout and its variants, we do not apply any rescaling of weights at test time. For best performance, the dataset should be normalized about zero so that modified images will not have a large effect on the expected batch statistics.
```

> [!notation]
> - $\hat{x}$ — the training input after the mask, the input the network is trained on: $\hat{x}$ is computed from the input $x$ and the drawn mask.
> - $c$ — the side of the square cutout region, in pixels.
> - $\mu$ — the mask: a vector in $\{0,1\}^d$ whose entries in the square are zero and whose other entries are one.

## Remarks

- The source does not write the operation as a formula; the equation above is its words of Section 3.2, where the source writes the mask as a `zero-mask`. The paper states that the size of the region is a more important hyperparameter than its shape but uses a square for simplicity, so "square" is the source's convention and not a part of the definition.
- The center of the square may lie near a border, so part of the mask can fall outside the image. The source reports that allowing this, rather than constraining the mask inside the image, was critical to good performance, and gives an alternative: apply a mask constrained within the image with probability 50%, so that the network sometimes receives unmodified images.
- Cutout differs from [[Dropout (definition)|dropout]], which zeroes individual units in the hidden layers: the masked region is contiguous and applied only at the input, so the dropped-out region is propagated through all subsequent feature maps, producing a final representation of the image which contains no trace of the removed input other than what can be recovered by its context, and the modified image is novel rather than noisy, which the source reads as placing cutout closer to data augmentation than to dropout. It also differs from weight scaling at test time: unlike dropout, cutout changes nothing when the network is evaluated.
- The source interprets cutout as applying a spatial prior to dropout in input space, and motivates it from object occlusion: models trained with it should use more of the image context rather than relying on a few key visual features.
- A targeted version, which masked the maximally activated features read from feature maps stored at each epoch, performed as well as the random fixed-size version in the source's experiments, so the simpler random version is the one defined here.
