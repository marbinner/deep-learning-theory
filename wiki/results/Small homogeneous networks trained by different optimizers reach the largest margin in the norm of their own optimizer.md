---
type: result
summary: On subsets of MNIST and CIFAR-10, normalized gradient descent, Signum, Adam and Muon each end with a larger margin in the norm that theory assigns to them than the optimizers of the other norms do.
rigor: empirical
provenance: published
source: "[[gronich2026implicit]]"
locator: "Section 6, Figure 1; Appendix D, Figures 2 and 3, Tables 1 and 2"
assumes: ["[[Odd-even MNIST task]]", "[[CIFAR-10]]", "[[Homogeneous network]]", "[[Kaiming initialization shrunk by a constant factor]]", "[[Logistic loss]]", "[[Adam]]", "[[Muon]]", "[[Sign descent (definition)]]"]
uses: ["[[Maximum-margin problem for homogeneous networks in a general norm]]"]
supports: ["[[A converging run of Muon or momentum steepest descent points to a KKT point of the margin problem in its own norm]]", "[[A converging run of Adam without a stability constant points to a KKT point of the infinity-norm margin problem]]"]
shows: ["[[Implicit bias]]"]
about: ["[[Optimizer-dependent implicit bias]]", "[[Implicit bias of homogeneous networks]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Train small homogeneous networks on two classes with the logistic loss, until the training loss is $10^{-8}$, with a learning rate proportional to $t^{-0.8}$. For a norm $\lVert \cdot \rVert$, measure the smallest margin of the normalized parameters, $\min_i q_i(\theta_t / \lVert \theta_t \rVert)$. Compare it between runs that differ only in the optimizer and its learning rate.

On 2,048 [[MNIST]] digits, odd against even, with two-layer networks with ReLU and with squared ReLU units:

- in the $\ell_2$ norm, normalized gradient descent, with and without momentum, has the largest margin;
- in the $\ell_\infty$ norm, Signum has the largest margin and [[Adam]] the second largest;
- in the largest spectral norm of a weight matrix, [[Muon]] has the largest margin and normalized gradient descent the second largest;
- in the larger of the spectral norm of the first layer and the $\ell_\infty$ norm of the output layer, Muon on the first layer with Adam on the output layer has a larger margin than Muon alone or Adam alone.

On 4,096 images of cats and airplanes from [[CIFAR-10]], with a four-layer ReLU network, the outcome is the same. Normalized gradient descent has the largest $\ell_2$ margin, Muon with Adam the largest margin in the mixed norm, and Signum the largest $\ell_\infty$ margin, with Adam second.

```quote
As expected, NGD (with and without momentum) achieves the largest $\ell_{2}$ margin, while Signum and Adam do so for the $\ell_{\infty}$ margin and Muon for ${\left\lVert\cdot\right\rVert}_{\mathrm{msp}}$. These findings seem to hold empirically for ReLU as well as squared ReLU, although the latter tends to achieve a higher margin value for $\ell_{\infty}$-maximizing algorithms. Signum appears to outperform Adam in terms of $\ell_{\infty}$ margin
```

## Method

- **MNIST.** One hidden layer, whose width the text does not give. Kaiming initialization without the correction for the activation, times 0.01. The output layer counts as a matrix with one row for Muon. The text does not say whether the batches are full.
- **CIFAR-10.** One convolutional layer with 16 channels and $3 \times 3$ filters, max pooling and three fully connected layers of hidden width 1,024. Kaiming initialization with the correction for ReLU, times 0.1. Full-batch training.
- **Optimizers.** Momentum 0.9; Adam with $\beta_1 = 0.9$, $\beta_2 = 0.999$ and a stability constant of $10^{-20}$. The initial learning rate was tuned for each optimizer and activation, so that the loss falls gradually to the target (Tables 1 and 2).
- **Repetitions.** Averages over 10 seeds, with one standard deviation shown.

## Remarks

- The runs are set up to be close to the theorems: the learning rate vanishes at the required speed, and the stability constant of Adam is far below the gradients. But they take finite steps, and they stop. The ReLU networks are also outside the theorems for optimizers with momentum. The ordering is the same for them.
- On MNIST the cosine between the parameters and the last iterate is above 0.99 throughout the second half of training, which fits the assumption that the direction converges. On CIFAR-10 the curve of Muon with Adam is lower, at about 0.986 halfway through training (computed from Figure 3).
- The experiment compares optimizers with each other. It does not test whether a final direction is a stationary point of the margin problem, or how far its margin is from the largest one possible. When training stops, the $\ell_\infty$ margin of Adam is about a third of that of Signum on MNIST (Figure 1) and about 4% of it on CIFAR-10 (Figure 3).
- The source reports no test error.
