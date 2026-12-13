---
type: result
summary: On MNIST the learning time of a deep linear network grows with depth from a scaled Gaussian initialization but not from a random orthogonal one.
rigor: empirical
provenance: published
source: "[[saxe2013exact]]"
locator: "Section 2, Figure 4, and Section 3, Figure 6A"
uses: ["[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

On MNIST, with deep linear networks whose hidden layers have $1000$ units and whose depths range from $3$ to $100$ layers in the source's counting of layers, which includes the input layer, that is from 2 to 99 weight matrices, the number of iterations needed for the training error to fall below a fixed threshold behaves as follows.

- With every layer initialized with independent random entries scaled so that back-propagated gradients keep their norm, the learning time grows with the number of layers.
- With every layer initialized as a random orthogonal matrix, the learning time does not grow with the number of layers.
- With greedy layer-wise unsupervised pretraining, the learning time does not grow with the number of layers either, and it is indistinguishable from the orthogonal case.
- In a separate experiment on the same data and architecture, with a decoupled initialization whose initial mode strength is $0.001$ (Figure 4 of the source), the learning time also stays bounded as the number of layers grows.

The experiments vary depth and the initialization; the data, the architecture otherwise, the optimizer and the threshold for the training error are held fixed.

```quote
As an alternative to greedy layerwise pre-training, [13] proposed choosing appropriately scaled initial conditions on weights that would preserve the norm of typical error vectors as they were backpropagated through the deep network. [...] With this scaling, in linear networks, both the forward propagation of activity, and backpropagation of gradients is typically norm-preserving. However, with this initialization, the learning time with depth on linear networks trained on MNIST grows with depth (Fig. 6A, left, blue). [...] In contrast, learning times with greedy layerwise pre-training do not grow with depth (Fig. 6A, left, green curve hiding under red curve), consistent with the predictions of our theory [...] We empirically show (Fig. 6A, left, red curve) that if we choose the initial weights in each layer to be a random orthogonal matrix (satisifying $W^{T}W=I$), instead of a scaled random Gaussian matrix, then this orthogonal random initialization condition yields depth independent learning times just like greedy layerwise pre-training (indeed the red and green curves are indistinguishable).
```

## Method

The networks are trained by batch gradient descent on the squared error of the MNIST classification task, with $784$ inputs and $10$ outputs, using the linearity to propagate only the input-output correlation matrix of the $50{,}000$ training examples. Depths are $3, 5, 8, 10, 14, 20, 28, 36, 44, 54, 64, 74, 84, 94$ and $100$ layers in the source's counting of layers, which includes the input layer. The learning rate is optimized separately for each depth over twenty values between $10^{-4}$ and $10^{-7}$, and the learning time is the iteration at which the training error first falls below $1.3 \times 10^{4}$. The scaled random initialization uses entries of standard deviation $1/\sqrt{m}$, which the source describes as Gaussian in its text and as uniform in the caption of the figure. The orthogonal initializations are obtained by a QR decomposition of random Gaussian matrices.

## Remarks

- The source argues that the scaled Gaussian and orthogonal initializations both preserve the norm of a typical vector propagated forward and backward, and that the orthogonal one in addition keeps the singular values of the product of the layers equal to one, while the product of Gaussian matrices develops a few large singular values and many small ones.
- The exact theory predicts depth-independent learning times only for the decoupled submanifold of weights, so the experiment is a test of which initializations find that submanifold.
- The source reports that the difference between the scaled Gaussian initialization and the orthogonal (or pre-training) one is modest at the depths of about six used in practice, and is magnified at larger depths (Section 3, after Fig. 6).
