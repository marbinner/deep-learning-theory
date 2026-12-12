---
type: paper
title: "Searching for MobileNetV3"
authors: [Andrew Howard, Mark Sandler, Grace Chu, Liang-Chieh Chen, Bo Chen, Mingxing Tan, Weijun Wang, Yukun Zhu, Ruoming Pang, Vijay Vasudevan, Quoc V. Le, Hartwig Adam]
year: 2019
venue: "2019 IEEE/CVF International Conference on Computer Vision (ICCV), pp. 1314-1324"
arxiv: "1905.02244"
doi: 10.1109/iccv.2019.00140
summary: "Introduces MobileNetV3, a pair of mobile vision models found by platform-aware NAS and improved by hand, with the hard swish nonlinearity, a piecewise-linear hard version of Swish, used in the second half of the network."
review: draft
---

## What it shows

- Introduces the hard swish nonlinearity as the input multiplied by a piecewise-linear hard sigmoid, replacing the sigmoid of Swish for speed on mobile devices and for quantization, and reports that its hard versions of sigmoid and Swish show no discernible difference in accuracy (Section 5.2).
- Uses the hard swish nonlinearity only in the second half of the model, finding that most of the benefits of Swish are realized by using it only in the deeper layers (Section 5.2), and places it in the initial filter layer and the last layers (Section 5.1, Tables 1 and 2).
- Finds MobileNetV3-Large and MobileNetV3-Small through platform-aware NAS complemented by NetAdapt and the network improvements of Section 5, and reports new state-of-the-art accuracy-latency trade-offs on ImageNet, COCO detection and Cityscapes segmentation (Sections 4, 5 and 6).

## Limits

The paper is empirical: it gives no theory of why the hard nonlinearity works, and its comparison of the hard and soft versions of the nonlinearities is an ablation on ImageNet with mobile-scale networks (Section 6.2.1). It states that a similar version of hard-Swish was recently proposed, which the source never compares with its own (its reference [2]: "R. Avenash and P. Vishawanth, In VISIGRAPP, 2019"; the wiki spells the second author's name "Viswanath", as the published record of that paper, DOI 10.5220/0007469604130420, writes it).
