---
type: result
summary: On CIFAR-10, a residual network and the same network with its shortcuts removed differ little at 20 layers and sharply at 110, the one without shortcuts staying at a test error of 16.44% and a training error of 8.73%.
rigor: empirical
provenance: published
source: "[[li2018visualizing]]"
locator: "Section 6, Figure 5 and Table 2 of the appendix"
unreported: [initialization, regime]
about: ["[[Residual connections]]", "[[Loss landscape]]"]
assumes: ["[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

Remove the shortcuts of a residual network and train the rest unchanged, and the loss surface changes with depth. On CIFAR-10 the 20-layer ResNet and the 20-layer ResNet without shortcuts are close, both with a test error near $8\%$; at 110 layers they are not, the network without shortcuts reaching a test error of $16.44\%$ and a training error of $8.73\%$ against $5.79\%$ and $0.042\%$ for the network with them ([[li2018visualizing]], Table 2 of its appendix). The source draws the surfaces as two-dimensional sections through the trained minimum in random filter-normalized directions, and reports that the contours of the deep network without shortcuts turn chaotic, with large regions where the gradient does not point towards the minimum, while those of the residual network keep the width and shape they had at 20 layers.

The paper is explicit that the picture is a drawing and not a measurement of the whole surface: a section says that the positive curvatures dominate, not that the function is convex, and it computes the smallest and largest eigenvalues of the Hessian over the same planes to check that the convex-looking regions have few negative eigenvalues relative to the positive ones (Section 6).

```quote
However, as network depth increases, the loss surface of the VGG-like nets spontaneously transitions from (nearly) convex to chaotic. [...] ResNet-110-noshort displays even more dramatic non-convexities, and becomes extremely steep as we move in all directions shown in the plot. [...] In Figure 5, we see that residual connections prevent the transition to chaotic behavior as depth increases. In fact, the width and shape of the 0.1-level contour is almost identical for the 20- and 110-layer networks.
```

## Method

The models are ResNet-20, -56 and -110 on CIFAR-10, and the same three with their shortcut connections removed, called ResNet-20/56/110-noshort, all trained by stochastic gradient descent with Nesterov momentum, batch size 128, weight decay 0.0005 for 300 epochs, the learning rate starting at 0.1 and divided by 10 at epochs 150, 225 and 275, except that the deeper networks without shortcuts use 0.01. Each surface is drawn in the plane through the trained minimum spanned by two random directions, with the directions normalized filter-wise so that networks of different widths can be compared; the test errors of Table 2 are for one run at one learning rate per architecture.

## Remarks

- Every number here is from one training run of one architecture on one data set, and the network without shortcuts is run at a learning rate ten times smaller than the one with them, which the source says the deeper ones need.
- A two-dimensional section through one point of parameter space is not the loss surface. The source shows that the picture is not an artifact of the projection by computing the extreme eigenvalues of the Hessian over the same planes, and it still cannot say what the surface looks like off them.
- The planes are chosen towards minima found from random starts, so what is drawn is the road between minima and not the neighbourhood of the initialization.
- The architecture of these networks is a convolutional image classifier with batch normalization; the paper reports no other task, and nothing here says what the shortcuts do to a loss surface without normalization, although the same paper reports that with batch normalization the surfaces of plain and residual networks come closer (Section 6, Figure 5 against its Figure 1).