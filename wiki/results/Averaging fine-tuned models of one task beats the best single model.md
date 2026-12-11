---
type: result
summary: The greedy soup of several models fine-tuned from one initialization with different hyperparameters beats the best model of a sweep, by 0.7 points for CLIP ViT-B/32 and reaching 90.94% top-1 for a soup of 14 of 58 ViT-G models.
rigor: empirical
provenance: published
source: "[[wortsman2022model]]"
locator: "Sections 3.3.1 and 3.3.2, Tables 1 and 4"
assumes: ["[[Fine-tuning (definition)]]"]
about: ["[[Task arithmetic and model merging]]"]
uses: ["[[Model soup (definition)]]"]
models: []
architectures: ["[[Transformers]]", "[[Convolutional networks]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

Fine-tune several models from the same pretrained initialization, each with its own hyperparameters, and average their weights ([[Model soup (definition)|model soup]]), either uniformly or by the greedy recipe that adds models in decreasing validation accuracy while the average's validation accuracy does not fall. The average beats the best individual model of the sweep: the greedy soup improves on the best of a 72-model hyperparameter sweep of CLIP ViT-B/32 by 0.7 points on ImageNet and by 0.5 points for ALIGN EfficientNet-L2, and the greedy soup over 58 ViT-G/14 models fine-tuned on ImageNet, which selects 14 of them, reaches 90.94% top-1 accuracy, a state of the art at the time, with no extra inference cost. The advantage correlates with the angle between the displacement vectors of the fine-tuned models from the shared initialization: pairs whose updates are more orthogonal tend to interpolate better (Section 3.2 of the source).

```quote
The greedy soup improves on over the best model in the hyperparameter sweep by 0.7 and 0.5 percentage points, respectively. [...] A model soup composed of ViT-G models achieves 90.94% on ImageNet [...], surpassing the previous state of the art of 90.88% attained by the CoAtNet model [...] while requiring 25% fewer FLOPs at inference time.
```

## Remarks

- The soups average models that share one pretrained initialization; averaging independently trained models is not what the source analyses, and the improvements on an ImageNet-22k-pretrained model are less substantial (Section 5 of the source).
- The correlation with orthogonality is a measurement on pairs of fine-tuned models (Figure 3 of the source); the analytical comparison of soup and logit-ensemble accuracy is an approximation valid when the logits are not far from linear (Section 4 of the source).
- Uniform soups only help when every model is accurate, which high learning rates break; the greedy soup excludes such models (Section 3.3.1 of the source).