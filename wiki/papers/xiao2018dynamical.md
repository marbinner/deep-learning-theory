---
type: paper
title: "Dynamical Isometry and a Mean Field Theory of CNNs: How to Train 10,000-Layer Vanilla Convolutional Neural Networks"
authors: [Lechao Xiao, Yasaman Bahri, Jascha Sohl-Dickstein, Samuel S. Schoenholz, Jeffrey Pennington]
year: 2018
venue: "Proceedings of the 35th International Conference on Machine Learning (ICML 2018), PMLR 80:5393-5402"
arxiv: "1806.05393"
summary: Derives a mean field theory of signal propagation in very deep convolutional networks, constructs random orthogonal convolution kernels, and introduces the Delta-Orthogonal initialization.
review: draft
---

## What it shows

- The mean field theory of signal propagation in a very deep convolutional network with periodic boundary conditions has the same fixed-point structure and the same order-to-chaos transition as the fully connected case: the covariance of the pre-activations recurses as a circular cross-correlation of the covariance map of the fully connected theory applied to it, and the fixed point is stable if and only if the two eigenvalues of the linearized map — one for the variance of a single input and one for the correlation between two inputs — are both below one (Sections 2.1.1 to 2.1.4).
- In contrast to fully connected networks, convolutional networks have a hierarchy of depth scales, one per Fourier mode of the covariance: only the modes with eigenvalue one of the cross-correlation operator — the spatially uniform ones along the cyclic diagonals — propagate without attenuation, even at criticality (Section 2.1.5).
- The matrix representation of the convolution operator is a block matrix with circulant blocks, so with i.i.d. weights its singular value distribution converges to the Marchenko–Pastur distribution and i.i.d. weights cannot achieve dynamical isometry; the random matrix analysis of Pennington et al. 2017 carries over to the convolutional setting (Section 2.2.1).
- A kernel is an orthogonal kernel when the convolution it defines preserves the norm of every input (Definition 2.1); Algorithm 1 constructs two-dimensional orthogonal kernels by block-wise convolutions of random orthogonal projections, for kernels with at most as many input channels as output channels (Section 2.3, Appendix C.1).
- A Delta-Orthogonal kernel places all of its variance in the spatial centre of the kernel and zero variance at every other offset: a random matrix with orthonormal rows at the centre entry and zeros elsewhere (Section 2.4, Algorithm 2). For this kernel the eigenvalues of the cross-correlation operator are all equal to one, all depth scales diverge, and signals propagate arbitrarily far along all Fourier modes (Section 2.4).
- Orthogonal initialization trains a 4,000-layer CNN on MNIST much faster than a critically tuned Gaussian one: test accuracy above 60% after one epoch and 95% after about 7 epochs, against below 60% after 90,000 training steps for the Gaussian (Section 3.2, Figure 5).
- Orthogonal initialization with spatially uniform variance trained on CIFAR-10 at depths from 32 to 8192 reaches 100% training accuracy at every depth except the 8192-layer network, which was stopped early, while the test accuracy decays with depth, generalizing only marginally better than a fully connected network at the deepest depths; the 2048-layer network reaches about 70% test accuracy, which the source ties to the attenuation of the spatially non-uniform modes (Sections 3.3 and 3.4, Figure 3).
- Vanilla CNNs of 1,250, 2,500, 5,000 and 10,000 layers, with no batch normalization, no residual connections and no learning rate decay, train with the Delta-Orthogonal initialization at a critical weight and bias variance and a tanh nonlinearity: the learning time measured in epochs is independent of the depth, reaching 99% test accuracy on MNIST and 82% on CIFAR-10 at 10,000 layers (Section 3.4, Figure 1).

## Limits

- The mean field theory takes the limit of a large number of channels and is checked against finite-size experiments rather than proved at finite width (Section 2.1.1).
- The claim that the attenuation of spatially non-uniform modes causes the loss of generalization at depth is a hypothesis: the source says it "hypothesize[s] that this type of signal degradation is harmful for generalization" (Section 1), that the test accuracy degrades with depth "likely because of attenuation of spatially non-uniform modes" (Figure 3), and reports that the observations "suggest" it (Section 3.3).
- The training results are on two datasets, MNIST and CIFAR-10, with the tanh activation and the paper's own vanilla CNN architecture with three early downsampling convolutions; the best CIFAR-10 accuracy with downsampling was 82% (Section 3).
- The construction of orthogonal kernels needs at most as many input channels as output channels, and its cost is cubic in the product of the width of the square kernel and the number of channels (Section 2.3, Appendix C.1).
