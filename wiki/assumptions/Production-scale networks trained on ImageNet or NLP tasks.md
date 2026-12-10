---
type: assumption
summary: "A list of the conditions that fix the setup of the spectra of production-quality pretrained networks: the data, the target, the architectures and the scale of the models."
source: "[[martin2018implicit]]"
locator: "Section 4.4"
assumes: ["[[ImageNet]]", "[[Convolutional network (definition)]]"]
review: draft
---

The weight matrix belongs to a large network of production quality, trained by its authors and examined as distributed, without retraining. The source treats this as one setting rather than as separate conditions, so this note lists the parts of the setup it fixes and has no `axis` of its own.

- **Data.** The network is trained on [[ImageNet]] or on a natural language processing task of the AllenNLP collection: machine comprehension, constituency parsing, semantic role labeling, coreference resolution or named entity recognition (Section 4.4, Tables 5 and 6).
- **Target.** The label of each example is the class the network is trained to predict, as distributed with the model; the source does not retrain any of these models and does not state the loss.
- **Architecture.** The models are the convolutional networks distributed with PyTorch — VGG, ResNet, Inception, DenseNet and AlexNet — and the AllenNLP text models, among the larger, state-of-the-art models of the time.
- **Regime.** The networks are production-scale: large, state-of-the-art models, trained by someone else on the full benchmark and distributed pre-trained. The spectral analysis is of a single snapshot of the weights, not of a run the source controls.

```quote
In addition to the models from Table 4 that we analyzed in detail, we have also examined the properties of a wide range of other pre-trained models, including models from both Computer Vision as well as Natural Language Processing (NLP). [...] This includes models trained on ImageNet, distributed with the pyTorch package, including VGG16, VGG19, ResNet50, InceptionV3, etc. [...] This also includes different NLP models, distributed in AllenNLP [51], including models for Machine Comprehension, Constituency Parsing, Semantic Role Labeling, Coreference Resolution, and Named Entity Recognition, giving a total of 84 linear layers.
```

## Remarks

- The condition names the kind of network whose weights are examined. It says nothing about the optimizer, the initialization or the loss, which the paper does not report for the models it did not train itself; a statement that lists those parts as unreported is stated under this condition.
- A statement about a network the source retrains, as the MiniAlexNet experiments do, is not covered by it: there the data is [[CIFAR-10]] and the algorithm is the one the source states.
