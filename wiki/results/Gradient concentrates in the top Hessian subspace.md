---
type: result
summary: In classification networks trained by SGD, the fraction of the gradient's squared norm in the subspace of the top k Hessian eigenvectors rises quickly toward one, where k is the number of classes.
rigor: empirical
provenance: published
source: "[[gurari2018gradient]]"
locator: "Section 2.1, Figure 1"
assumes: ["[[MNIST]]", "[[CIFAR-10]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]", "[[No explicit regularization]]"]
unreported: [initialization]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
about: ["[[Effective dimension of the training trajectory]]"]
review: draft
---

Consider a classification problem with $k$ classes and a network with $p$ parameters $\theta$, trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] with the [[Cross-entropy loss|cross-entropy loss]] on [[MNIST]] or [[CIFAR-10]]. The networks are a [[multilayer perceptron]] with two hidden layers of 100 units, a convolutional network, and a ResNet-18 (Section 2.1, Figure 1). The runs use vanilla SGD with batch size $64$ and learning rate $\eta = 0.1$ unless a run says otherwise, use [[No explicit regularization|no regularization]] by default, and evaluate the gradient and Hessian on the entire training set (Sections 2.1 and 2.2, Table 1). Let $H$ be the Hessian of the training objective $\mathcal{L}(\theta)$, let $V_{\mathrm{top}}$ be the subspace spanned by its top $k$ eigenvectors, and let

$$f_{\mathrm{top}} = \frac{\lVert P_{\mathrm{top}}\nabla \mathcal{L}(\theta)\rVert^2}{\lVert \nabla \mathcal{L}(\theta)\rVert^2}$$

be the fraction of the squared norm of the gradient in $V_{\mathrm{top}}$, where $P_{\mathrm{top}}$ is the orthogonal projection onto $V_{\mathrm{top}}$. During the early stages of training, $f_{\mathrm{top}}$ starts out small and quickly grows to a value close to one: the gradient concentrates in the top Hessian subspace.

> [!notation]
> - $V_{\mathrm{top}}$ — the top subspace: the span of the top $k$ eigenvectors of the Hessian $H$ at $\theta$.
> - $P_{\mathrm{top}}$ — the orthogonal projection onto $V_{\mathrm{top}}$.
> - $f_{\mathrm{top}}$ — the fraction of the squared norm of the gradient of $\mathcal{L}$ that lies in $V_{\mathrm{top}}$.

```quote
Now, let $V_{\rm top}$ be the subspace of tangent space spanned by the top $k$ eigenvectors of the Hessian; we will call this the top subspace.
Let $V_{\rm bulk}$ be the orthogonal subspace.
The gradient at this point can be written as a sum $g(\theta)=g_{\rm top}+g_{\rm bulk}$ where $g_{\rm top}$ ($g_{\rm bulk}$) is the orthogonal projection of $g$ onto $V_{\rm top}$ ($V_{\rm bulk}$).
[...]
Figure 1 shows this fraction for common datasets and network architectures during the early stages of training.
The fraction starts out small, but then quickly grows to a value close to 1, implying that there is an underlying dynamical mechanism that is driving the gradient into the top subspace.
For these experiments, training was carried out using vanilla stochastic gradient descent on a variety of realistic models and dataset combinations. However, measurements of the gradient and Hessian were evaluated using the entire training set.
```

## Method

The paper computes the top $k$ eigenvectors of the Hessian of the full training loss during training by SGD, and plots the fraction $f_{\mathrm{top}}$ against training step for each dataset and architecture (Section 2.1, Figure 1); Appendix A describes the numerical methods, and the paper reports that the empirical results were replicated in two independent implementations. The same measurement in further runs is reported in Appendix D (variable learning rate, batch size, no hidden layers, softplus activation, random labels, and Adam) and summarized through the cosine overlap between the gradient and the Hessian-gradient product in Table 1.

## Remarks

- The finding is the local alignment of the gradient with the top Hessian subspace; the paper says this does not by itself prove that training stays in that subspace and presents a toy model and a linear argument as support (Sections 1, 3 and 4).
- The paper also reports that the overlap is large when the gradient and Hessian are computed on a test set, except when labels are randomized (Section 2.2).
