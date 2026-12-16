---
type: result
summary: On MNIST, a LeNet-5-Half student distilled on 24,000 inputs crafted from the teacher alone, with no original data, reaches 98.77% accuracy, 0.15 points below hard-label training on all 60,000 real images and 0.48 below distillation on them.
rigor: empirical
provenance: published
source: "[[nayak2019zero]]"
locator: "Section 4.1 and Table 1"
assumes: ["[[MNIST]]", "[[Knowledge distillation (definition)]]", "[[Cross-entropy loss]]", "[[Knowledge distillation loss]]", "[[Adam]]", "[[Augmentation distribution]]", "[[LeNet-5 weights initialized from a truncated normal and biases with zeros]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Knowledge distillation]]"]
review: draft
---

On [[MNIST]], a LeNet-5-Half student distilled from a LeNet-5 teacher on 24,000 crafted inputs, the Data Impressions, and no original data sample reaches 98.77% accuracy, against 98.92% for the same student trained on all 60,000 real images with hard labels and 99.25% for distillation on the original data: the crafted-inputs result is 0.15 points below hard-label training and 0.48 below full-data distillation. The paper calls it "close to the full data (classical) Knowledge Distillation" relative to the few-data and data-free baselines it compares the student with, which reach 86.70% and 92.47%. Each crafted input is optimized so that the teacher's softmax output matches a target vector sampled from a Dirichlet distribution whose concentration parameters are the row of a class-similarity matrix of the teacher, computed from the cosine between the template weight vectors of its final layer. The transfer set contains no image of the teacher's training data; the student is first trained on the crafted inputs and then finetuned on a mixture of Data Impressions and augmented Data Impressions, and the paper does not say whether that mixture adds real samples.

```quote
The MNIST dataset has $60000$ training images and $10000$ test images of handwritten digits. [...] Also, it performs close to the full data (classical) Knowledge Distillation while using only $24000$ DIs, i.e., $40\%$ of the the original training set size.
```

## Method

Empirical. The teacher is a LeNet-5 trained on all 60,000 MNIST training images with the cross-entropy loss. The class-similarity matrix is the cosine between the template weight vectors of the teacher's final layer, normalized to $[0,1]$; each row becomes the concentration parameter of a Dirichlet distribution over softmax vectors. An input is crafted by optimizing it so that the teacher's softmax output matches a sampled target (Eq. 3 of the source). Half of the crafted inputs are generated with $\beta_1 = 1.0$ and half with $\beta_2 = 0.1$ of the scaling factor of the concentration (Section 4 of the source); the student is trained on them with the distillation loss only, at temperature 20. The crafted inputs are augmented by scaling, translation, rotation and flipping. The student is trained with [[Adam]], learning rate $0.01$, batch size 512 and at most 2,000 epochs, and is then finetuned on a mixture of Data Impressions and augmented Data Impressions with learning rate $0.001$ (appendix 2.1 of the source); the paper does not say whether that mixture includes original samples. The weights are initialized from a truncated normal with standard deviation 0.1 and the biases with zeros (appendix 1). The MNIST test set has 10,000 images (Section 4.1); the paper does not say on which of its sets the accuracies of Table 1 are measured.

## Remarks

- The result does not turn on real samples of the teacher's training distribution: the Data Impressions are visually far from them, though some show clearly visible patterns of the objects they stand for, and the crafting objective pays no explicit attention to visual detail (Section 3.4 of the source).
- The paper compares two ways of crafting inputs: one-hot targets, "Class Impressions", and the Dirichlet-sampled targets, "Data Impressions", and reports the latter consistently better (Section 4.5 of the source).
- On Fashion-MNIST the student is again close to full-data distillation (79.62% against 89.66%, Section 4.2 of the source); on CIFAR-10 it is not (69.56% against 80.04% for hard-label training and 80.08% for full-data distillation, and the paper calls the result "competitive", Section 4.3). Section 4.4 of the source sweeps the transfer-set size from 1% to 80% of the training set and reports that more crafted inputs are needed as the dataset becomes more complex; this page records the MNIST result.

> [!notation]
> - $\beta$ — the scaling factor of the Dirichlet concentration parameter, $1.0$ and $0.1$ in the paper's runs.