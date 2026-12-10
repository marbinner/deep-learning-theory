---
type: result
summary: Convolutional networks trained on CIFAR-10 and on CIFAR-100 develop similar representations in their early layers, and the similarity is much lower with untrained networks.
rigor: empirical
provenance: published
source: "[[kornblith2019similarity]]"
locator: "Section 6.3, Figure 7"
assumes: ["[[CIFAR-10]]", "[[CIFAR-100]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, algorithm]
shows: ["[[Representational similarity]]"]
quantity: ["[[Centered kernel alignment (definition)]]"]
review: draft
---

Models of the same convolutional architecture trained on [[CIFAR-10]] and on [[CIFAR-100]] develop similar representations in their early layers, as measured by the [[Centered kernel alignment (definition)|centered kernel alignment]] between the same layer of a model of each kind. The similarity is much lower between a trained network and an untrained one, and the source reads this as these representations requiring training.

```quote
CKA can also be used to compare networks trained on different datasets. In Figure 7, we show that models trained on CIFAR-10 and CIFAR-100 develop similar representations in their early layers. These representations require training; similarity with untrained networks is much lower. We further explore similarity between layers of untrained networks in Appendix F.3.
```

## Method

The similarity is computed on the CIFAR-10 test set in one panel of the source's figure and on the CIFAR-100 test set in the other, and is averaged over ten models of each kind, which is 45 pairs. The source reports neither the distribution of the initializations, nor the training loss, nor the optimizer, so those parts of the setup are not conditions here.

## Remarks

- The source does not report how far the shared early layers reach, nor whether the same holds for two datasets whose images differ in kind rather than in their labels.
- The source also reports the layer similarities of untrained networks in Appendix F.3.
