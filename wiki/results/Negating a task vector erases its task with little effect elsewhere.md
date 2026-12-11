---
type: result
summary: Negating the task vector of a task drops a CLIP image classifier's accuracy on its eight target tasks by 45.8 percentage points, with little change on the ImageNet control task.
rigor: empirical
provenance: published
source: "[[ilharco2023editing]]"
locator: "Section 3.1, Table 1"
assumes: ["[[Fine-tuning (definition)]]"]
about: ["[[Task arithmetic and model merging]]", "[[Catastrophic forgetting]]"]
uses: ["[[Task vector]]", "[[Task arithmetic (definition)]]"]
models: []
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

Fine-tune a CLIP model on each of eight image classification tasks, form a [[Task vector]] per task, and apply the [[Task arithmetic (definition)|negation]] $\tau_{\mathrm{new}} = -\tau$ to the pretrained model, with the scaling chosen on a held-out validation set. The result is much worse on the tasks the vectors came from and barely changed elsewhere: negating the task vectors lowers the average accuracy on the eight target tasks of a ViT-L/14 by 45.8 percentage points with little loss on the ImageNet control task, while a random vector of the same magnitude hardly changes the target accuracy and [[Fine-tuning (definition)|fine-tuning]] by gradient ascent severely deteriorates the control task.

```quote
As shown in Table 1, negating the task vectors is the most effective editing strategy for decreasing accuracy on the target task with little impact on the control task. For example, negative task vectors decrease the average target accuracy of ViT-L/14 by 45.8 percentage points with little change in accuracy on the control task. In contrast, using a random vector does not have much impact on target accuracy, while fine-tuning with gradient ascent severely deteriorates performance on control tasks.
```

## Remarks

- The eight target tasks are Cars, DTD, EuroSAT, GTSRB, MNIST, RESISC45, SUN397 and SVHN, and the control task is ImageNet; the average accuracy on the target tasks falls from 64.8% (pre-trained) to 19.0% (negative task vector) on ViT-L/14 (Table 1 of the source), and the control task from 75.5% to 72.9%.
- The same operation on GPT-2 Large lowers toxic generations from 4.8% to 0.8% with perplexity on WikiText-103 within 0.5 points of the pretrained model (Table 2 of the source), so the erasure is not confined to image classifiers.
- The scaling term is determined on held-out validation sets; the source does not report the fine-tuning hyperparameters in the main text.