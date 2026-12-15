---
type: result
summary: On CIFAR-10, replacing the planar convolutions of a 44-layer residual network by p4m group convolutions lowers the test error from 9.45% to 6.46% at an approximately fixed parameter count.
rigor: empirical
provenance: published
source: "[[cohen2016group]]"
locator: "Section 8.2, Table 2"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent with momentum]]"]
unreported: [initialization, objective, regime]
about: ["[[Inductive bias of architectures]]"]
architectures: ["[[Equivariant networks]]", "[[Convolutional networks]]"]
review: draft
---

On [[CIFAR-10]] split into $40$k training, $10$k validation and $10$k testing images, take the 44-layer residual network of the source, trained by [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]] at initial learning rate $0.05$ and momentum $0.9$, with the learning rate divided by $10$ at epochs $50$, $100$ and $150$ and training continued for $300$ epochs. Replace every planar convolution by a $p4m$ group convolution and divide the number of filters in every group-convolutional layer by roughly $\sqrt{8}$, so that the number of parameters is left approximately invariant. The test error falls from $9.45\%$ to $6.46\%$, with $2.64$ million parameters for the planar network against $2.62$ million for the group-convolutional one. With moderate data augmentation (horizontal flips and small translations) the same comparison is $5.61\%$ against $4.94\%$.

## Method

Section 8.2 of [[cohen2016group]] and its Table 2. The baseline is the ResNet44 of the source: an initial convolution, then three stages of seven residual blocks each (fourteen convolution layers per stage), with $32$, $64$ and $128$ filters at the three stages, followed by a final classification layer, so $44$ layers in all, and a stride of $2$ in the first convolution of the second and third stages. The $p4m$ network replaces every convolution by the group convolution of the group $p4m$ — the group of all compositions of translations, mirror reflections, and rotations by multiples of $90$ degrees about any center of rotation in the square grid — and uses $11$, $23$ and $45$ filters at the three stages so that the parameter count is approximately the same. The training procedure is stochastic gradient descent with momentum at the learning rate and schedule stated above. The reported numbers are test error rates; the source does not report the initialization, and it reports two sizes of residual network (44 and 26 layers) on one data set rather than a scaling regime.

## Remarks

- The comparison is at an approximately fixed parameter count: the group-convolutional feature maps are $8$ times larger, and the source says the size of the internal representation increases while the number of parameters is left approximately invariant (Section 8.2).
- The source also reports the same substitution in the All-CNN-C architecture of Springenberg et al. (2015), where the test error falls from $9.44\%$ to $7.59\%$, and it reports $p4$ convolutions as an intermediate case (Table 2). This note states the residual-network comparison, the one for which the paper gives the optimizer.
- The result is an observation on one data set and one architecture family. It does not say that the symmetry is the cause of the improvement, and it does not measure the number of samples needed.
- The source says that radical differences in model sizes and architectures make it difficult to infer the intrinsic merit of a technique from such comparisons, and that the cited alternatives might do better in larger networks (Section 8.2).
