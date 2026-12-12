---
type: paper
title: "The Many Faces of Robustness: A Critical Analysis of Out-of-Distribution Generalization"
authors: [Dan Hendrycks, Steven Basart, Norman Mu, Saurav Kadavath, Frank Wang, Evan Dorundo, Rahul Desai, Tyler Zhu, Samyak Parajuli, Mike Guo, Dawn Song, Jacob Steinhardt, Justin Gilmer]
year: 2021
venue: "2021 IEEE/CVF International Conference on Computer Vision (ICCV)"
arxiv: "2006.16241"
doi: 10.1109/iccv48922.2021.00823
summary: Introduces four real-world distribution-shift datasets including ImageNet-Renditions (ImageNet-R), and finds that diverse data augmentation and larger models improve robustness on real-world shifts.
review: draft
---

## What it shows

- Introduces four real-world distribution-shift datasets: ImageNet-Renditions (ImageNet-R), StreetView StoreFronts (SVSF), DeepFashion Remixed (DFR) and Real Blurry Images (Section 3).
- On ImageNet-R, diverse data augmentation (Style Transfer, AugMix, DeepAugment) and larger models reduce the error rate while ImageNet-21K pretraining hardly helps (Table 1, Section 5.2); self-attention does not help — the paper observes that it increases the IID/OOD gap (Section 5.2) — and the supplementary Table 8 reports that CBAM and SE hurt robustness.
- Improvements on the synthetic benchmark ImageNet-C transfer to the real-world benchmarks, against the claim that synthetic and natural robustness are decoupled (Section 5.2).
- No single method improves robustness on all four benchmarks (Table 4).

## Limits

- The results are empirical, on ResNet and ResNeXt models of the sizes tested in the paper; the paper itself states that no evaluated method consistently improves robustness across all distribution shifts.
