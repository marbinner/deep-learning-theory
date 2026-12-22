---
type: result
summary: "In a two-layer quadratic network and a one-layer transformer trained by gradient descent on modular addition, the tangent kernel changes little until the training set is fitted and drastically afterwards."
rigor: empirical
provenance: published
source: "[[mohamadi2024why]]"
locator: "Figures 1, 2 and 5; Sections 3.2 and 4.2; Appendix A"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Homogeneous network]]", "[[PyTorch default initialization]]", "[[Squared loss]]", "[[Cross-entropy loss]]", "[[Gradient descent (definition)]]"]
uses: ["[[Neural tangent kernel (definition)]]"]
shows: ["[[Grokking]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking arises when a network first fits in the lazy regime and leaves it late]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]", "[[Transformers]]"]
review: draft
---

On modular addition, the [[Neural tangent kernel (definition)|tangent kernel]] of a network changes little until the training set is fitted and drastically afterwards, and generalization comes late as well. The change is the Frobenius norm of the difference between the kernel matrix at step $t$ and at the start. The source reports this in three settings, each trained by gradient descent with a tiny penalty on the largest absolute weight:

- a two-layer network with quadratic activation that learns to tell whether $a + s \equiv c \pmod P$ from the triple $(a, s, c)$, with the squared loss;
- the same network as a classifier with $P$ outputs, with the cross-entropy loss;
- a one-layer transformer as a classifier.

In the first setting the change after the fit is larger by orders of magnitude. In the other two the source calls the change before the fit negligible.

In both forms of the two-layer network, a smaller scale of the initial weights narrows the gap between the training and the test curves, and in the end removes it. In the first form, both accuracies then improve more slowly.

```quote
Shrinking the scale of initialization can mitigate grokking in the regression task, eventually eliminating of the gap between train and test accuracies (at the cost of slower improvement in each). [...] We see that the change in empirical NTK is orders of magnitude larger after overfitting the training set, implying that most feature learning happens only later, supporting our hypothesis that the initial overfitting occurs roughly in the kernel regime. [...] Change of eNTK up to the point of fitting the training set is negligible. The eNTK has a drastic change only after fitting the whole training set, implying minimal feature learning until past overfitting.
```

> [!notation]
> - $a$, $s$, $c$ — the three residues of an input in the first setting.

## Method

- **Two-layer network, squared loss.** Plain gradient descent with learning rate 1 and a penalty of strength $10^{-4}$ on the largest absolute weight, for 50,000 to 200,000 steps, from an initialization after He et al. The training set has $2P^{2.25}$ of the $P^3$ triples. Figure 2 uses $P = 47$ and several scales of the initial weights. The kernel is evaluated on 20,000 random points.
- **Two-layer network, cross-entropy loss.** Gradient descent in which each step is divided by the norm of the gradient, with learning rate 10 and a penalty of strength $10^{-20}$, for up to 100,000 steps, from the same kind of initialization. The training set has $2P^{5/3}$ of the $P^2$ pairs. The kernel is that of the first output coordinate, on the training data.
- **One-layer transformer.** Full-batch gradient descent with learning rate 0.25 and a penalty of strength $10^{-20}$, from the default initialization of PyTorch, on $2P^{5/3}$ pairs, for several moduli.

The caption of Figure 2 says that its curves are accuracies. The captions of Figures 1 and 5 speak of statistics on the training and test set without naming the quantity, so the source does not show whether the test loss has the same delay. The source gives no number of seeds.

## Remarks

- This is the direct check of the first phase that the explanation by a lazy start claims, on the task on which grokking was first reported. The effect of the initial scale alone does not separate it from explanations by the weight norm, which predict the same.
- The change of the kernel is not divided by the size of the kernel. This wiki's reading: in the runs with the cross-entropy loss, weights that keep growing after the fit raise this number even if the features do not change, because the output of the network is cubic in its weights and the steps have a fixed length. The source does not rule this out.
- [[mallinar2024emergence]] measure the features of a similar network in another way and see one of their two measures improve almost linearly from the start on all four operations they try, while the other is delayed for addition and subtraction (Section 6). They train with AdamW, small batches and weight decay, so the two findings are not about the same runs. For a one-layer transformer trained with AdamW and weight decay, [[kumar2023grokking]] report that the loss quickly departs from that of the linearized network although the transformer groks (Appendix 14).
