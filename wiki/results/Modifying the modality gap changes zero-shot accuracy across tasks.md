---
type: result
summary: "Shifting CLIP's embeddings to modify the modality gap changes zero-shot top-1 accuracy on CIFAR10, CIFAR100, EuroSAT, SVHN and HatefulMemes, with an optimal direction that differs by task."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 5.1, Table 1, and Supplementary Figure 10"
assumes: ["[[Downstream zero-shot image classification with CLIP]]", "[[Two-encoder multimodal model]]", "[[Symmetric contrastive loss over paired modalities]]"]
unreported: [initialization, algorithm, regime]
uses: ["[[Modality gap (definition)]]"]
explains: ["[[Modality gap]]"]
review: draft
architectures: ["[[Transformers]]"]
---

On the five downstream tasks of [[Downstream zero-shot image classification with CLIP|zero-shot image classification with CLIP]], shifting the embeddings along the [[Modality gap (definition)|modality gap]] vector changes top-1 accuracy relative to the original unshifted gap. The source reports that modifying the gap by shifting embeddings can improve different downstream tasks, and that whether increasing or decreasing the gap is optimal differs between tasks (Table 1 and Supplementary Figure 10).

```quote
We study whether changing the gap will affect CLIP (ViT-B/16)’s performances on various downstream tasks,
including coarse-grained classification (CIFAR10 and CIFAR100), fine-grained classification (EuroSAT (22)), and optical character recognition (SVHN, HatefulMemes (28)).
Metric and prompt for each task are shown in Supp. Table 4. Here we use the simple method to change the gap by shifting the embeddings introduced in Sec 4.2. [...] Modifying the gap by shifting the embeddings can improve different downstream tasks compared to the original gap without shifting embeddings (Table 2). Details of performance vs gap distance curves are shown in Supp. Figure 10.
```

## Method

The gap is changed by shifting the embeddings of CLIP (ViT-B/16) along the modality gap vector computed as in Section 4.2, and top-1 accuracy is measured on CIFAR10, CIFAR100, EuroSAT, SVHN and HatefulMemes with the prompts and metrics of Supplementary Table 4 (Section 5.1). The source reports the accuracy against gap distance curves in Supplementary Figure 10 and summarizes the optimal direction per task in Table 1.

## Remarks

- The source's text refers to Table 2 in the results paragraph while the table of zero-shot accuracies is Table 1; the note quotes the source's words and cites the table by its caption in the paper (Table 1, Section 5.1).
- The source says its objective is to understand the modality gap and not to propose a method to close it or to improve downstream performance (Section 5.1).
- The result is an empirical association between a hand-applied gap shift and accuracy, not a claim that the gap alone determines accuracy or that retraining at another gap gives the same change.
