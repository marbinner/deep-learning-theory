---
type: result
summary: On binary MNIST and CIFAR-10 tasks with a fully connected network, Adam on MNIST and CIFAR-10 or Entropy-SGD on MNIST breaks the flatness-generalization correlation, while the function-space prior remains correlated.
rigor: empirical
provenance: published
source: "[[zhang2021why]]"
locator: "Section 5.3 and Figure 4"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Trained by vanilla SGD, Adam, or Entropy-SGD]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, regime]
quantity: ["[[Sharpness (definition)]]"]
about: ["[[Flat minima]]"]
review: draft
---

On binary classification tasks built from MNIST and CIFAR-10, the source trains a two-hidden-layer fully connected network with $40$ ReLU units per hidden layer, varying the generalization gap by adding an attack set of mislabeled examples. Flatness is measured by a quantity proportional to the Frobenius norm of the Hessian of the cross-entropy loss. For vanilla SGD, flatness correlates with generalization, though less tightly than the log prior of the learned function. Changing the optimizer to Adam on MNIST and CIFAR-10 or to Entropy-SGD on MNIST breaks the flatness-generalization correlation on the fully connected network while the prior-generalization correlation remains intact (Figure 4). The source reports that the breakdown persists under overtraining and for Hessian-eigenvalue measures.

```quote
SGD-variants can break the flatness-generalization correlation, but not the $\log P(f)$-generalization correlation. The figures show generalization v.s. $\log P(f)$ or flatness for the FCN trained on (a) and (d) – MNIST with Entropy-SGD; (b) and (e) – MNIST with Adam; (c) and (f) – CIFAR-10 with Adam. [...]
Their generalization performance, however, does not significantly vary from plain SGD, and this is reflected in the priors of the functions that they find. More importantly, fig. 4 shows that the generalization-flatness correlation can be broken by using these optimizers, whereas the $\log P(f)$-generalization correlation remains intact. A similar breakdown of the correlation persists upon overtraining and can also be seen for flatness measures that use Hessian eigenvalues (fig. S11 to fig. S16).
```

## Method

The datasets are binary versions of MNIST (digits $0$ to $4$ against $5$ to $9$) and CIFAR-10 (cars against cats), with $500$ and $5000$ training examples respectively. The architecture of the optimizer comparison is a two-hidden-layer fully connected network with $40$ ReLU units per layer. Generalization is varied by training on a clean training set together with an attack set of mislabeled examples of varying size. Flatness is measured by a quantity proportional to the Frobenius norm of the Hessian of the cross-entropy loss at the first epoch with zero training error. The optimizers compared are vanilla SGD, Adam on MNIST and CIFAR-10, and Entropy-SGD on MNIST, with default TensorFlow hyperparameters. The source also trains a ResNet-50 on CIFAR-10 in Section 5.2 and reports in Section 5.3 less deterioration when comparing SGD with Adam for ResNet-50.

## Remarks

- For the ResNet-50 on CIFAR-10 the source reports less deterioration when comparing SGD with Adam, and says the exact nature of the optimizer effects remains subtle (Section 5.3); this observation is not part of the correlation breakdown claimed here for the fully connected network.
- The flatness proxy is not reparameterization-invariant; the paper also shows that parameter rescaling produces a sharp spike in the measure while leaving the function unchanged (Section 5.4).
