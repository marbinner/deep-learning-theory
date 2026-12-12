---
type: definition
kind: object
family: initialization
summary: "Convolutional initialization in which each layer's kernel is zero at every window offset except the centre, which holds a random matrix with orthonormal rows."
axis: initialization
source: "[[xiao2018dynamical]]"
locator: "Section 2.4 and Algorithm 2"
distribution: other
variant-of: "[[Orthogonal initialization]]"
review: draft
---

The kernel of a convolutional layer is **delta-orthogonally initialized** when the layer's kernel is zero at every offset of the window except its spatial centre, and the centre holds a random matrix with orthonormal rows: the entries of the kernel tensor $\Gamma$ are

$$\Gamma(\beta, \beta', i, j) = \begin{cases} \mathrm{H}(i, j) & \text{if } \beta = \beta' = \lfloor s / 2 \rfloor, \\ 0 & \text{otherwise,} \end{cases}$$

where $\mathrm{H}$ is a random matrix with orthonormal rows — as many rows as the layer has input channels and as many columns as it has output channels — $\beta, \beta'$ are the two coordinates of one spatial position within the $s \times s$ window of the two-dimensional convolution, and $s$ is the window's width in spatial positions; the kernel holds $\mathrm{H}$ only at the centre position, where the two coordinates are equal and both are $\lfloor s / 2 \rfloor$, and is zero at every other position. The source's construction is orthogonal: an [[Orthogonal initialization|orthogonal kernel]], by its Definition 2.1, is a kernel whose convolution preserves the norm of every input, $\lVert \Gamma \ast Z \rVert = \lVert Z \rVert$ for every input $Z$; its Algorithm 1 constructs such kernels whenever the layer has no more input channels than output channels, and the source says the delta-orthogonal kernel is generated from Algorithm 1 with a one-position window, padded with appropriate zeros, or directly from its Algorithm 2. In the mean field theory of the source the variance profile of the kernel over the offsets is then the one-hot vector, for which the eigenvalue of every Fourier mode of the covariance is one and every depth scale diverges: a signal propagates without attenuation along all Fourier modes. The source presents the random orthogonal convolution kernels its Algorithm 1 generates, which the delta-orthogonal kernel is, as an ingredient necessary for [[Dynamical isometry (definition)|dynamical isometry]], the conditioning of the network's input-output Jacobian. The source reports that vanilla convolutional networks of up to $10{,}000$ layers — no batch normalization, no residual connections — train with this initialization at a critical weight and bias variance and a tanh activation.

```quote
This kernel places all of its variance in the spatial center of the kernel and zero variance elsewhere. In this case, the eigenvalues $\lambda_{\alpha,\alpha^{\prime}}$ are all equal to $1$ and all depth scales diverge, implying that signals can propagate arbitrarily far along all Fourier modes. [...] If we combine this special averaging vector with the orthogonal initialization of the previous section, we obtain a powerful new initialization scheme that we call Delta-Orthogonal Initialization. Matrices of this type can be generated from Algorithm 1 with $\Bbbk=1$ and padding with appropriate zeros or directly from Algorithm 2 in the SM.
```

> [!notation]
> - $\Gamma$ — the kernel tensor of a convolutional layer, as a four-index object: $\Gamma(\beta, \beta', i, j)$ is the coefficient of output channel $j$ for input channel $i$ at the spatial offset $(\beta, \beta')$ within the window.
> - $\mathrm{H}$ — the random matrix with orthonormal rows that a delta-orthogonal kernel holds at the centre of its window: as many rows as the layer has input channels and as many columns as it has output channels.
> - $Z$ — an input of the convolution: a tensor of channels over the positions of a grid, the object the kernel convolves in the norm-preserving identity.
> - $s$ — the width of the square window of a two-dimensional convolution in spatial positions; the centre offset of the kernel is $\lfloor s / 2 \rfloor$.
> - $\beta, \beta'$ — the two coordinates of one spatial position within the window of a two-dimensional convolution; the kernel holds $\mathrm{H}$ only at the centre position, where $\beta = \beta' = \lfloor s / 2 \rfloor$.

## Remarks

- The source gives the construction as Algorithm 2: a random matrix $\mathrm{H}$ with orthonormal rows is drawn, and the kernel tensor is set to $\mathrm{H}$ at the centre offset and to zero at every other offset, where the centre is the middle offset of the source's square window of spatial width written `$\Bbbk$`. The same kernel is available in TensorFlow as the `ConvolutionDeltaOrthogonal` initializer, and the source says it can also be generated from its Algorithm 1 for orthogonal kernels with a one-position window and padding with zeros.
- The initialization combines two ideas of the source. In its Section 2.2.1 the singular values of the input-output Jacobian of a network with i.i.d. weights converge to the Marchenko–Pastur distribution, and the network cannot achieve [[Dynamical isometry (definition)|dynamical isometry]]; to achieve it, the singular values of both the weight matrices and the activation-derivative matrices should be close to orthogonal — the singular values of the latter are made arbitrarily close to one by choosing a small value for the fixed-point variance of a single input, and by using an activation like $\tanh$ that is smooth and linear near the origin — and the source presents the random orthogonal convolution kernels its Algorithm 1 generates, which the delta-orthogonal kernel is, as an ingredient necessary for dynamical isometry (Sections 2.2.1 and 2.3, Discussion). The mean field theory of the source finds that a convolutional network has a hierarchy of depth scales, one per Fourier mode of the covariance, and that at criticality only the spatially uniform modes propagate without attenuation; the one-hot variance profile over the offsets of the delta-orthogonal kernel sets the eigenvalue of every mode to one, so that all depth scales diverge and every mode propagates (Sections 2.1.5 and 2.4).
- The property `distribution` is given as `other`: the source draws the centre matrix $\mathrm{H}$ as a random matrix with orthonormal rows and sets every other entry of the kernel to zero; it is neither the Gaussian ensemble nor the uniform distribution over scaled orthogonal matrices of [[Orthogonal initialization]].
- The source's experiments train vanilla convolutional networks — no batch normalization, no residual connections, no learning rate decay — of $1{,}250$, $2{,}500$, $5{,}000$ and $10{,}000$ layers on MNIST and CIFAR-10 with the tanh activation at a critical weight and bias variance, and report that the learning time in epochs is independent of the depth, with $99\%$ test accuracy on MNIST and $82\%$ on CIFAR-10 at $10{,}000$ layers (Section 3.4, Figure 1). These are the source's measurements on its own architecture, not a theorem.
