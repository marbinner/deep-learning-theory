---
type: definition
kind: procedure
family: regularizer
summary: "A data augmentation that, with a fixed probability, replaces a randomly sized and randomly placed rectangle of a training image with random pixel values, during training."
axis: algorithm
source: "[[zhong2020random]]"
locator: "Section 4.1, Algorithm 1"
penalizes: "The training images: with a fixed probability each image of a mini-batch is replaced, in a rectangle of random area and aspect ratio at a random location inside the image, by random pixel values, so the network is trained on images with various levels of occlusion."
stochastic: yes
review: draft
---

**Random erasing** is a [[Augmentation distribution|data augmentation]] of images that occludes a random rectangle of each training image during training, so that the network is trained on images with various levels of occlusion. The source introduces it for convolutional networks and evaluates it on image classification, object detection and person re-identification ([[zhong2020random]], Sections 1 and 4.1). For a training image of width $w_{\mathrm{im}}$ and height $h_{\mathrm{im}}$, whose area is $a = w_{\mathrm{im}} h_{\mathrm{im}}$, each image of a mini-batch undergoes the operation independently with probability $q$ and is kept unchanged with probability $1 - q$. When it is chosen, the erasing rectangle is drawn in three steps: its area $a_{\mathrm{e}}$ is drawn so that the area ratio $a_{\mathrm{e}} / a$ lies between $s_{\min}$ and $s_{\max}$; its aspect ratio $r_{\mathrm{e}}$ is drawn between $r_{\min}$ and $r_{\max}$; and its placement follows from its size, a corner being drawn and the area, the aspect ratio and the corner redrawn until the rectangle lies fully inside the image. The height and the width of the rectangle follow from its area and its aspect ratio,

$$h_{\mathrm{e}} = \sqrt{a_{\mathrm{e}} \times r_{\mathrm{e}}}, \qquad w_{\mathrm{e}} = \sqrt{a_{\mathrm{e}} / r_{\mathrm{e}}},$$

and finally every pixel of the rectangle is assigned a random value from $0$ to $255$. In the ablation of the source (Section 5.1.2, Table 2) the erased pixels can also take a constant value — the mean ImageNet pixel value $[125, 122, 114]$, $0$ or $255$; all four schemes outperform the baseline, random values perform approximately as well as the ImageNet mean, and both outperform the two constants. The source applies the operation in training (Section 4.1) and states that it is parameter learning free; it says nothing about test time and nothing about the loss.

```quote
In training, Random Erasing is conducted with a certain probability. For an image $I$ in a mini-batch, the probability of it undergoing Random Erasing is $p$, and the probability of it being kept unchanged is $1-p$. [...] Random Erasing randomly selects a rectangle region $I_{e}$ in an image, and erases its pixels with random values. [...] The size of $I_{e}$ is $H_{e}=\sqrt{S_{e}\times r_{e}}$ and $W_{e}=\sqrt{\frac{S_{e}}{r_{e}}}$. [...] With the selected erasing region $I_{e}$, each pixel in $I_{e}$ is assigned to a random value in [0, 255], respectively.
```

> [!notation]
> - $w_{\mathrm{im}}$, $h_{\mathrm{im}}$ — the width and the height of the training image, in pixels; the source writes the image `I` and its size `W×H`, letters the wiki reserves.
> - $a$ — the area of the training image, $a = w_{\mathrm{im}} h_{\mathrm{im}}$; the source writes it `S`, which the wiki reserves for the training sample.
> - $q$ — the probability that an image of a mini-batch undergoes the operation, and $1 - q$ the probability that it is kept unchanged; the source writes it `p`, which the wiki reserves for the number of trainable parameters.
> - $a_{\mathrm{e}}$ — the area of the erasing rectangle; the source writes it `S_e`.
> - $s_{\min}$, $s_{\max}$ — the lower and the upper end of the range from which the area ratio $a_{\mathrm{e}} / a$ of the rectangle is drawn; the source writes them `s_l` and `s_h`.
> - $r_{\mathrm{e}}$ — the aspect ratio of the erasing rectangle; the source writes it `r_e`.
> - $r_{\min}$, $r_{\max}$ — the lower and the upper end of the range from which the aspect ratio $r_{\mathrm{e}}$ is drawn; the source writes them `r_1` and `r_2`.
> - $h_{\mathrm{e}}$, $w_{\mathrm{e}}$ — the height and the width of the erasing rectangle; the source writes the rectangle `I_e` and its size `H_e×W_e`.

## Remarks

- The source draws the rectangle's placement as a point, one corner of the rectangle, and takes the region given by that corner and the opposite one, redrawing the point, the area and the aspect ratio until the rectangle lies fully inside the image (Algorithm 1); this note gives no letter to the corner, because the letters the source gives it are the wiki's symbols for an input and a label.
- The rectangle is redrawn until it lies fully inside the image (Algorithm 1).
- The source compares random erasing with [[Dropout (definition)|dropout]] and with adding random noise pixel by pixel to the input: dropout on the image layer and random noise do not improve the accuracy at any strength tried, while random erasing does (Section 5.1.2, Table 3). Against random cropping, which the source says may crop off the corners of the object while random erasing occludes part of the object and keeps its overall structure, random erasing re-assigns the erased pixels with random values, which the source reads as adding block noise to the image (Section 1); the two are complementary (Section 2 and Section 4.4, which reports the experiment of Section 5.1.2).
- The source motivates the method from occlusion: the collected training samples exhibit limited variance in occlusion, and training images with various levels of occlusion are generated so that the model becomes robust to occluded objects (Section 1). It reports that on CIFAR-10 test images occluded by a random rectangle whose aspect ratio is drawn from $[0.3, 3.33]$ the error of a model trained with random erasing grows slowly, reaching 56.36% at an occluded area of half the image against 75.04% for the baseline (Section 5.1.2, Figure 5).
- The paper reports that random erasing requires no parameter learning and can be integrated with most CNN-based recognition models without changing the learning strategy (Sections 1 and 2), that it generates images with very little computation, in effect computationally free (Section 2), and that it is complementary to random flipping and random cropping: the three together reach 4.31% test error on CIFAR-10 with ResNet18 (pre-act), against 5.17% for the baseline without augmentation (Section 5.1.2, Table 4).
- For object detection the source implements three schemes of where to erase: on the whole image (IRE), in the bounding box of each object (ORE), or in both (I+ORE) (Section 4.3).