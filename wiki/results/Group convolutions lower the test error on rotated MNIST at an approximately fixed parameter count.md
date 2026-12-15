---
type: result
summary: On rotated MNIST, replacing the planar convolutions of a seven-layer convolutional network by p4 group convolutions lowers the test error from 5.03% to 2.28% at an approximately fixed parameter count.
rigor: empirical
provenance: published
source: "[[cohen2016group]]"
locator: "Section 8.1, Table 1"
assumes: ["[[Rotated MNIST]]", "[[Adam]]"]
unreported: [initialization, objective, regime]
about: ["[[Inductive bias of architectures]]"]
architectures: ["[[Equivariant networks]]", "[[Convolutional networks]]"]
review: draft
---

On [[Rotated MNIST]], take the seven-layer convolutional network of the source: seven layers of $3 \times 3$ convolutions, $4 \times 4$ in the final layer, $20$ channels in each, rectified linear activations, batch normalization, dropout, and max-pooling after the second layer, trained with the [[Adam]] optimizer. Replace each convolution by a $p4$ group convolution — the group of all compositions of translations and rotations by multiples of $90$ degrees about any center of rotation in the square grid — divide the number of filters by $2$ so that the number of parameters is left approximately fixed, and add max-pooling over rotations after the last convolution layer; the resulting network is trained without dropout. The test error falls from $5.03\%$ to $2.28\%$.

## Method

Section 8.1 of [[cohen2016group]] and its Table 1. The baseline Z2CNN is seven layers of $3 \times 3$ convolutions with $4 \times 4$ kernels in the final layer, $20$ channels per layer, rectified linear activations, batch normalization, dropout, and max-pooling after the second layer, trained with the Adam algorithm. The P4CNN replaces every convolution by a $p4$ group convolution, divides the number of filters by $2$ to keep the parameter count approximately fixed, adds max-pooling over rotations after the last convolution layer, and is trained without dropout. The reported numbers are test error rates; the source does not report the initialization or the loss, and it reports one size of network and one size of data set rather than a scaling regime.

## Remarks

- The comparison is at an approximately fixed parameter count: the $p4$ feature maps are four times larger (Section 8.2), and the source divides the filters by two to compensate (Section 8.1).
- The source states the Adam optimizer in the paragraph that sets up the baseline network and does not restate it when it describes the P4CNN; this note reads the P4CNN as trained with the same optimizer, without dropout.
- The result is an observation on one data set and one architecture family. It does not say that the symmetry is the cause of the improvement, and it does not measure the number of samples needed.
- The source says the baseline outperforms the models tested by Larochelle et al. (2007) when trained on $12$k images and evaluated on $50$k, but does not match the previous state of the art, which uses prior knowledge about rotations (Section 8.1).
