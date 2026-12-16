---
type: result
summary: "Increasing CLIP's modality gap from 0.82 to 0.97 on FairFace reduces the fraction of offensive top-1 predictions consistently for all race groups, with a 0.0008 drop in top-1 accuracy."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 5.2, Table 2, and Appendix B.2"
assumes: ["[[FairFace]]", "[[Two-encoder multimodal model]]", "[[Symmetric contrastive loss over paired modalities]]"]
unreported: [initialization, algorithm, regime]
uses: ["[[Modality gap (definition)]]"]
explains: ["[[Modality gap]]"]
review: draft
architectures: ["[[Transformers]]"]
---

On [[FairFace]], zero-shot CLIP (ViT-B/32) classification is evaluated with embeddings shifted along the [[Modality gap (definition)|modality gap]] vector computed on MSCOCO. Increasing the gap from $0.82$ to $0.97$ reduces the fraction of images whose top-1 prediction is offensive consistently for all race groups (Table 2), with a minor top-1 accuracy drop of $0.0008$ (Appendix B.2).

```quote
We found that increasing the gap from $0.82$ to $0.97$ reduces denigration harms consistently for all races (Table 2).
Meanwhile, we only observe a minor $0.0008$ top-1 accuracy drop (Appendix B.2).
```

## Method

CLIP (ViT-B/32) is evaluated zero-shot on the 10,954 images of the evaluation set of FairFace with the 14 FairFace classes plus 4 non-human classes and 3 crime-related classes. The embeddings are shifted along the modality gap vector calculated on MSCOCO as in Section 4.2, and the reported quantity is the fraction of images whose top-1 prediction is offensive (Section 5.2). Appendix B.2 reports the top-1 accuracy dropping from $0.5817$ to $0.5739$ at the gap of $0.97$.

## Remarks

- The gap shift is computed with the gap vector on MSCOCO and applied to FairFace evaluation embeddings; the source does not report a gap vector computed on FairFace itself.
- Appendix B.2 reports that making the gap too small ($d = 0.07$) or too large ($d = 1.29$) exacerbates two different kinds of bias and lowers accuracy, so the reported improvement is at an intermediate gap rather than monotone in the gap.
- The result is an empirical effect of a hand-applied shift of embeddings, not of retraining CLIP.
