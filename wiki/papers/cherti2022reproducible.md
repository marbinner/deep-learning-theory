---
type: paper
title: "Reproducible scaling laws for contrastive language-image learning"
authors: [Mehdi Cherti, Romain Beaumont, Ross Wightman, Mitchell Wortsman, Gabriel Ilharco, Cade Gordon, Christoph Schuhmann, Ludwig Schmidt, Jenia Jitsev]
year: 2022
venue: "arXiv preprint, arXiv:2212.07143; a version with minor extension appeared at the 2023 IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR 2023), pp. 2818-2829"
arxiv: "2212.07143"
doi: 10.1109/CVPR52729.2023.00276
summary: "The technical report of OpenCLIP: CLIP models of five vision-transformer scales retrained from scratch on the open LAION datasets, a power law of zero-shot performance in scale, and the open weights of all the trained models."
review: draft
---

## What it shows

- On LAION data the zero-shot top-1 accuracy on ImageNet follows a power law in model scale, data scale and the number of samples seen during pre-training, with larger models benefiting from larger data and samples seen scale (Figure 1, Section 4.1).
- The training recipe of the original CLIP is followed closely, with larger batch sizes: the InfoNCE loss, Adam with decoupled weight regularization (the paper writes "i.e., AdamW") with weight decay 0.2, a cosine annealing schedule adapted to the number of samples, and mixed precision, switching from float16 to bfloat16 at the larger scales where float16 produced loss spikes (Section 3.2).
- The measured models span ViT-B/32, ViT-B/16, ViT-L/14, ViT-H/14 and ViT-g/14 on LAION-80M, LAION-400M and LAION-2B with 3B, 13B and 34B samples seen, with restricted measurements at the two largest scales (34B samples seen for H/14, 13B for g/14); the strongest measured model reaches 78% ImageNet zero-shot top-1 (ViT-H/14, LAION-2B, 34B samples seen) (Section 3.2, Section 4.1).
- Extrapolating the fitted power law, a ViT-G/14 CLIP model trained on 68B image-text samples from scratch is predicted to reach 81.9% zero-shot top-1 accuracy on ImageNet; the paper's tables list G/14 predictions at 3B, 13B, 34B and 68B samples seen, of which only the g/14 and H/14 measured points are marked as measured (Abstract, Section 4.1, Table 4).
- Scaling behavior differs between OpenCLIP models pre-trained on LAION and OpenAI CLIP models pre-trained on WIT-400M: CLIP pre-trained on WIT has the larger advantage on ImageNet and the robustness datasets, which the paper hypothesizes originates from the different pre-training datasets (Section 4.1).
- All models and the evaluation workflow are open-sourced, including the largest public CLIP models (Section 1, Appendix C).

## Limits

- The ViT-G/14 of Table 25 and the extrapolations of Table 4 are not among the trained models: the training runs stop at ViT-g/14 (1408-wide vision tower), and the paper's own words say the largest scales it measured were H/14 at 34B and g/14 at 13B samples seen (Section 3.2, Table 18).
- The card of the released ViT-bigG/14 weights says the training procedure "will soon be discussed by a blog post on laion.ai", and the report itself gives no training details of a G/14 model.
- The batch sizes of the large runs are 86-88K samples globally (Section 3.2), and Table 18 gives the batch size per GPU worker.