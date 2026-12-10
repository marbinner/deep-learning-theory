---
type: result
summary: On MNIST, differentially private SGD gives a model whose test accuracy is close to its training accuracy, while the gap of the non-private model grows with the number of epochs.
rigor: empirical
provenance: published
source: "[[abadi2016deep]]"
locator: "Section 5.2"
assumes: ["[[MNIST]]", "[[Cross-entropy loss]]", "[[Differentially private SGD (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: ["initialization"]
quantity: "[[Generalization gap (definition)]]"
about: ["[[Differential privacy and memorization]]"]
review: draft
---

On MNIST, the model trained with differentially private SGD has a small difference between its accuracy on the training set and on the test set. The non-private model, trained on the same data, has a gap that grows with the number of epochs.

```quote
One attractive consequence of applying differentially private SGD is the small difference between the model’s accuracy on the training and the test sets, which is consistent with the theoretical argument that differentially private training generalizes well [6]. In contrast, the gap between training and testing accuracy in non-private training, i.e., evidence of overfitting, increases with the number of epochs.
```

## Method

The experiment is the MNIST experiment of [[abadi2016deep]]: a $60$-dimensional PCA projection and one hidden layer of $1{,}000$ ReLU units, trained with the procedure of [[Differentially private SGD (definition)]] at three noise levels, and the same architecture trained without privacy. The training and test accuracies are recorded against the number of epochs, together with the privacy cost of each run.

## Remarks

- The statement is an observation about the two runs in the paper, not a theorem that every private algorithm has a small gap. The paper attributes the small gap to the generalization properties of differential privacy, which it cites rather than proves.
- The finding is on MNIST only; the paper does not report the same comparison for CIFAR-10.
- The paper does not report how the MNIST network is initialized, so the part is listed under `unreported`.
- The generalization gap is a quantity, so it is measured in the setup and does not restrict one.
