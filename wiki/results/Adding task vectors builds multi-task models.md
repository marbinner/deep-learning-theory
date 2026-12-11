---
type: result
summary: Adding pairs of task vectors from eight image classification tasks yields one model reaching 98.9% of the accuracy of two specialized fine-tuned models, and adding all eight reaches 91.2% average normalized accuracy.
rigor: empirical
provenance: published
source: "[[ilharco2023editing]]"
locator: "Section 4.1, Figures 2 and 3"
assumes: ["[[Fine-tuning (definition)]]"]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Task vector]]", "[[Task arithmetic (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

Fine-tune a CLIP model on each of eight image classification tasks (Cars, DTD, EuroSAT, GTSRB, MNIST, RESISC45, SUN397 and SVHN), form a [[Task vector]] per task, and add them with the [[Task arithmetic (definition)|task arithmetic]] operation of addition. The model of the summed vector, with the scaling chosen on a held-out validation set, is competitive with two specialized fine-tuned models on all tasks at once: pairs of task vectors reach 98.9% of the accuracy of the two specialized fine-tuned models on average, and when all eight task vectors are available the best model produced by adding them reaches 91.2% average normalized accuracy in one model, against 100% for eight specialized models.

```quote
As shown in Figure 2, adding pairs of task vectors leads to a single model that outperforms the zero-shot model by a large margin, and is competitive with using two specialized models (98.9% normalized accuracy on average). [...] When all task vectors are available, the best model produced by adding task vectors reaches an average performance of 91.2%, despite compressing several models into one.
```

## Remarks

- The accuracy is normalized per task by the accuracy of the model fine-tuned on that task, so that one is the average of eight specialized models; the source reports the normalized numbers.
- The scaling term is determined on held-out validation sets; the source does not report the objective or the fine-tuning hyperparameters for the merged models in the main text.
- The result concerns CLIP vision transformers fine-tuned on image classification tasks; the source's natural-language experiments add externally fine-tuned T5 task vectors and report smaller gains (Section 4.2).