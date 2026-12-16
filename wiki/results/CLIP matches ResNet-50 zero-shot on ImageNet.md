---
type: result
summary: "The best CLIP model, trained on 400 million image-text pairs, reaches 76.2% top-1 zero-shot accuracy on ImageNet, matching the original ResNet-50 without its 1.28 million labeled training images."
rigor: empirical
provenance: published
source: "[[radford2021learning]]"
locator: "Section 3.1.3 and Table 1"
assumes: ["[[OpenAI-WIT]]", "[[ImageNet]]", "[[Image-text contrastive loss]]", "[[Trained with AdamW and an explicit weight decay]]"]
unreported: [initialization]
uses: ["[[Zero-shot image classifier from image-text similarity]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Among the CLIP models trained from scratch on [[OpenAI-WIT]], the best model reaches 76.2% top-1 zero-shot accuracy on [[ImageNet]] and 95% top-5 accuracy, matching the performance of the original ResNet-50 despite using none of the 1.28 million crowd-labeled training images of ImageNet. The accuracy is obtained by the [[Zero-shot image classifier from image-text similarity]] built from ImageNet's class names.

```quote
In Table 1 we compare Visual N-Grams to CLIP. The best CLIP model improves accuracy on ImageNet from a proof of concept 11.5% to 76.2% and matches the performance of the original ResNet-50 despite using none of the 1.28 million crowd-labeled training examples available for this dataset. Additionally, the top-5 accuracy of CLIP models are noticeably higher than their top-1, and this model has a 95% top-5 accuracy, matching Inception-V4 (Szegedy et al., 2016).
```

## Method

The source reports zero-shot top-1 and top-5 accuracy on ImageNet for CLIP models trained on OpenAI-WIT, using the names of ImageNet's classes as the candidate texts of the zero-shot classifier (Sections 3.1.2 and 3.1.3, Table 1). The best model is ViT-L/14@336px (Section 2.5). The training recipe is given in Sections 2.3 to 2.5 (Adam with decoupled weight decay, cosine learning-rate schedule, batch size 32,768, 32 epochs, learnable temperature), while the distribution of initial parameters is not reported.

## Remarks

- The source cautions that the comparison to Visual N-Grams is not a controlled methods comparison: the CLIP system was trained on a dataset about 10 times larger, uses a vision model requiring nearly 100 times more compute per prediction, and likely used over 1000 times the training compute (Section 3.1.3).
- The zero-shot classifier depends on the class names and prompts; prompt engineering and ensembling across prompts raise zero-shot performance by almost 5 points on average across 36 datasets, and by almost 5 points on ImageNet over the contextless class name (Section 3.1.4).
- The source reports that zero-shot CLIP is weak on several specialized, complex or abstract tasks such as EuroSAT, RESISC45, PatchCamelyon, CLEVRCounts, GTSRB and KITTI Distance (Section 3.1.5).
