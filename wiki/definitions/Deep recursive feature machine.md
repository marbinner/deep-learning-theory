---
type: definition
kind: procedure
aliases: [Deep RFM]
summary: A deep kernel machine that at each layer fits a kernel ridge regression, projects the data onto the square root of the average gradient outer product of the fit, and applies a random feature map.
axis: [architecture, algorithm]
source: "[[beaglehole2024average]]"
locator: "Algorithm 1"
review: draft
---

Let $\{k_l\}_{l=1}^{L+1}$ be kernels, $\{\Phi_l\}_{l=1}^{L}$ random feature maps, and let the ridge parameter be a constant, the source writing it as an input of the algorithm; the source's experiments and its Theorem 5.3 set it to zero (ridgeless regression). The **Deep Recursive Feature Machine** (Deep RFM) of depth $L$ iterates, for $l = 1, \dots, L$, on the data $X_l$ (starting from the inputs $X_1 = X$):

1. normalize the data column-wise, dividing each column of $X_l$ by its $\ell_2$ norm;
2. fit the kernel regression with coefficients $Y (k_l(X_l, X_l) + \text{ridge}\, I)^{-1}$ and form the predictor $f_l(\cdot)$ as those coefficients times the kernel matrix;
3. compute the [[Average gradient outer product (definition)|average gradient outer product]] $G_l$ of $f_l$ with respect to $X_l$;
4. transform the data, $X_{l+1} \leftarrow \Phi_l(G_l^{1/2} X_l)$,

and after the last layer fits the final regression the same way. The random feature maps are usually realized as $\Phi_l(\cdot) = \varphi(W_l \cdot + b_l)$ with $W_l$ a matrix of standard Gaussian or uniform entries and $\varphi$ the ReLU or cosine activation, so that each step projects the data onto the square root of the AGOP of a fitted kernel machine and then passes it through an untrained random feature map. The source's Algorithm 1 takes one AGOP estimation step per layer; the Recursive Feature Machine of [[radhakrishnan2022mechanism]] iterates its two steps to convergence within a layer.

```quote
Deep RFM iteratively generates representations by mapping the input to that layer with the AGOP of the model w.r.t. this input, and then applying an untrained random feature map. [...] The high-dimensional feature maps $\Phi_{l}(\cdot)$ are usually realized as $\sigma(W_{l}\cdot+\,b_{l}),$ where $W_{l}$ is a matrix with standard Gaussian or uniform entries, $b_{l}$ is an optional bias term initialized uniformly at random, and $\sigma$ is the ReLU or cosine activation function. Thus, $\Phi_{l}$ typically serves as a random features generator. [...] Note that the Deep RFM as defined here considers only one AGOP estimation step in the inner-optimization of RFM, while multiple iterations are used in Beaglehole et al. (2023).
```

> [!notation]
> - $\Phi_l$ — the random feature map applied after the projection at layer $l$ of the Deep Recursive Feature Machine.
> - $Y$ — the matrix of one-hot labels of the training sample, with one column per sample. Here $Y$ stands for the labels, not for an output layer.

## Remarks

- The Deep RFM is the deep form of the [[Recursive feature machine]]: one layer of it is one pass of kernel regression, projection onto the square root of the AGOP, and a random feature map. [[beaglehole2024average]] introduced it to model deep feature learning, following a convolutional form of the same idea for convolutional networks, for which this wiki has no note.
- The projection onto $G_l^{1/2}$ is the only step that reads the data's relation to the labels; the random feature map is untrained. The source shows empirically that the within-class variability collapse of its features comes from the projection and that the random feature map worsens it.
- The source writes the data as columns of a matrix with one column per sample, and the AGOP sum over all $Kn$ samples of $K$ classes, writing that count `N`; this wiki stacks samples in the rows of $X$ and averages over $n$.