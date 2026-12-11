---
type: result
summary: The high-norm tokens of vision transformers sit on patches similar to their neighbours, hold little local but more global information, and vanish when learnable register tokens are appended to the input.
rigor: empirical
provenance: published
source: "[[darcet2024vision]]"
locator: "Section 2, Figures 3 to 5, Table 1; Section 3.2, Figures 7 and 8, Tables 2 and 3"
unreported: [target, initialization, regime]
architectures: []
review: draft
---

In vision transformers of three training recipes — the supervised DeiT-III, the text-supervised OpenCLIP and the self-supervised DINOv2 — the tokens that carry roughly ten times the norm of the others (a cutoff of 150 in DINOv2 ViT-g/14, where 2.37% of tokens are above it) appear around the middle of the model, only after one third of training and only in the three largest sizes among Tiny to Huge, and only on patches whose cosine similarity to their four neighbours right after the patch embedding is high: uniform background areas whose information is redundant. Linear probes read much less of the patch's position and of the patch's pixels from these tokens than from normal tokens (average distance to the true position 22.8 against 41.7 pixels and position-prediction top-1 accuracy 5.09 against 0.79, while the reconstruction L2 error is larger for the outlier token, 25.23 against 18.38), and the paper reads the lower probing scores as the outlier tokens storing less local patch information, while a logistic regression trained on a single such token as the whole representation of an image reaches ImageNet-1k top-1 accuracy of 69.0 against 65.8 for a normal token and 86.0 for the `[CLS]` token. Appending learnable register tokens to the input, discarded at the output, removes the high-norm tokens entirely in all three recipes, does not regress ImageNet, ADE20k or NYUd linear probing (DINOv2 84.3 to 84.8 top-1), and raises LOST object discovery on DINOv2 and DeiT-III features on VOC 2007 (DINOv2 from 35.3 to 55.4 corloc); on OpenCLIP features the performance is slightly worse with registers, 37.1 against 38.8 corloc.

```quote
We observe that they are tokens with roughly 10x higher norm at the output and correspond to a small fraction of the total sequence (around 2%). [...] This suggests that outlier tokens contain more global information than other patch tokens. [...] We propose the following interpretation to these elements: the model learns to recognize patches containing little useful information, and recycle the corresponding tokens to aggregate global image information while discarding spatial information.
```

## Method

The models are trained with the three published recipes: DeiT-III on ImageNet-22k at the ViT-B settings, OpenCLIP on a licensed text–image corpus at ViT-B/16, and DINOv2 on ImageNet-22k at ViT-L. The norm distribution of the output tokens is measured per model (Figure 3); the similarity to neighbours is measured on the tokens right after the patch embedding layer (Figure 5(a)); the probes are linear models trained on the patch embeddings of DINOv2-g to predict the position of each patch and to reconstruct its pixels (Figure 5(b)), and to predict the image class from one patch token chosen at random among high-norm or normal tokens (Table 1). The register experiments train DINOv2 ViT-L/14 with 0, 1, 2, 4, 8 or 16 registers (Figure 8) and evaluate linear probing on ImageNet, ADE20k segmentation and NYUd depth estimation (Table 2) and LOST on PASCAL VOC 2007 and 2012 and COCO 20k (Table 3).

## Remarks

The paper says it "has not been able to fully determine which aspects of the training led to the appearance of artifacts in different models": the pre-training paradigm plays a part, since OpenCLIP and DeiT-III show outliers at both size B and L, and model size and training length also matter. The reading of the tokens as places where the model stores global information is the authors' hypothesis, supported by the probing results and by the register fix, not a measurement of what the tokens store. DINO shows no artifacts; the paper calls DINO the exception. The high-norm tokens of vision transformers are the parallel the [[xiao2024efficient]] paper draws to its attention sinks, and the two papers were written in parallel; this note records what [[darcet2024vision]] itself measures.
