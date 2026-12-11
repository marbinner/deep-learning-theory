---
type: paper
title: "CLEVR: A Diagnostic Dataset for Compositional Language and Elementary Visual Reasoning"
authors: [Justin Johnson, Bharath Hariharan, Laurens van der Maaten, Li Fei-Fei, C. Lawrence Zitnick, Ross Girshick]
year: 2017
venue: "Proceedings of the IEEE Conference on Computer Vision and Pattern Recognition (CVPR) 2017, pp. 2901-2910"
arxiv: "1612.06890"
summary: Introduces CLEVR, a synthetic dataset of 100,000 rendered images of simple 3D shapes with 999,968 automatically generated questions represented as executable programs, and uses it to analyse the visual reasoning of six VQA systems.
review: draft
---

## What it shows

- Introduces a diagnostic dataset for visual question answering, built from rendered scenes of three shapes with two sizes, two materials and eight colours, and from questions generated from 90 question families (Section 3).
- Reports the composition of the dataset: 100,000 images and 999,968 questions, of which 853,554 are unique, split into 70,000 training, 15,000 validation and 15,000 test images (Section 3, Figure 3).
- Represents each question as a functional program over the scene graph, so that a question's type, size and the reasoning it requires are known exactly (Section 3).
- Evaluates six VQA systems and finds that they struggle with short-term memory, long reasoning chains, the semantics of spatial relationships and compositional generalization to new attribute combinations (Sections 4 and 5).

## Limits

- The paper states no theorem; it reports the construction of a dataset and the accuracies of the systems it evaluates.
- The paper stresses that accuracy on CLEVR is not an end in itself: a hand-crafted system with explicit knowledge of the CLEVR universe might work well but would not generalize to real-world settings, so the dataset should be used with other VQA datasets (Section 1).
- The systems are trained and evaluated on CLEVR alone, with ResNet-101 features pretrained on ImageNet that are not fine-tuned (Section 4.1).
