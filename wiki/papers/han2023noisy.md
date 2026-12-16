---
type: paper
title: "Noisy Correspondence Learning with Meta Similarity Correction"
authors: ["Haochen Han", "Kaiyao Miao", "Qinghua Zheng", "Minnan Luo"]
year: 2023
venue: "IEEE/CVF Conference on Computer Vision and Pattern Recognition (CVPR) 2023"
arxiv: "2304.06275"
summary: A meta-learning similarity correction that corrects the similarity of mismatched cross-modal pairs by a learned correction network, with a meta-knowledge guided data purification, improving cross-modal retrieval under noisy correspondence.
review: draft
---

## What it shows

- A meta-learning framework that learns a similarity correction network to determine whether two modalities correspond, using both matched and mismatched meta-data (Section 3.2).
- A meta-knowledge guided data purification that uses the learned correction to purify the training data (Section 3.3).
- Experiments on cross-modal retrieval benchmarks showing the method outperforms existing noisy-correspondence methods (Section 4).

## Limits

- The source states the noise ratios it trains and tests on — 20%, 50% and 70% on synthesized noise, and about 3% to 20% on the web-collected CC152K — but no fraction at which training fails, and gives no theoretical guarantee.
- The mismatched pairs are the "noisy correspondence" of web-crawled data: pairs whose two records do not correspond, with no assumption that they share a coarse category.
- The correction network is learned by bi-level optimization, so its quality depends on the meta-data it is trained on.