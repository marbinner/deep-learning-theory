---
type: result
summary: On CIFAR-10, global average pooling before the readout raises the test accuracy of the convolutional neural tangent kernel at every depth it tries, and the 11-layer kernel reaches 77.43% against 65.90%.
rigor: empirical
provenance: published
source: "[[arora2019exact]]"
locator: "Section 5 and Table 1"
assumes: ["[[CIFAR-10]]", "[[Gaussian filters at initialization]]", "[[Infinitely many channels]]", "[[Kernel regression with a fixed kernel]]", "[[Squared loss]]"]
uses: ["[[Convolutional neural tangent kernel]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

In the experiments of the source on [[CIFAR-10]], a [[Convolutional neural tangent kernel|convolutional neural tangent kernel]] whose convolutional stack is followed by a global average pooling layer and then a dense readout is more accurate than the kernel of the same stack with the dense readout applied to the whole tensor. The kernel with global average pooling is a variant of that object: the first and last layers are fixed, so the recursion starts from $\Theta^{(0)} = 0$ and the last layer has no covariance term, and the final value is the mean over all $P^2Q^2$ entries of the kernel tensor rather than its trace (Section H). It is computed exactly, in the limit of [[infinitely many channels]], with [[Gaussian filters at initialization]], and a [[Kernel regression with a fixed kernel|fixed-kernel regression]] is fitted to the labels with the [[Squared loss|squared loss]]. The source reports the increase as 8% to 10%. In its Table 1 the increase is from 6.0 points at depth 3 to 13.0 points at depth 21; the 11-layer kernel reaches 77.43% test accuracy with global average pooling against 65.90% without it, and at depth 6 the two reach 76.73% and 66.03%.

```quote
Third, the global average pooling operation can significantly increase the classification accuracy by 8% - 10% for both CNN and CNTK.
```

## Method

The kernels are computed exactly by the algorithm of [[The convolutional neural tangent kernel is computed exactly in polynomial time]], on the full CIFAR-10 training set, and the regression of the labels is fitted by solving with the kernel matrix, as in the source's Appendix A. The images are the $32 \times 32$ colour images of CIFAR-10, the filters are $3 \times 3$ with stride one and zero padding, and the depth of the network is 3, 4, 6, 11 or 21 layers in total, counting the readout. The labels are encoded as $-0.1$ for the other classes and $0.9$ for the correct one. No data augmentation, batch normalization, dropout or weight decay is used. The source reports, for each learning rate in $\{0.1, 1, 10\}$, the average over three trials of the finite network and keeps the best; the kernel has no training run to average over.

## Remarks

- The comparison is between two kernels of the same depth, one with global average pooling and one without, so it is about the architecture of the kernel and not about the depth. The same table shows that the accuracy of the kernel varies with the depth, from 64.09% to 66.03% for the vanilla kernel and from 70.47% to 77.43% for the kernel with global average pooling over the depths from 3 to 21.
- The source reports the same increase for the finite convolutional networks of the same architecture, and says that it expects techniques that improve a network to benefit the kernel too. That is the source's expectation, not a result of the experiment.
- The kernel is the one of [[infinitely many channels]], so the finding is about the kernel and not about a finite network; the gap between the kernel and the finite network is [[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]].
