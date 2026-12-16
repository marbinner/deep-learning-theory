---
type: paper
title: "Zero-Shot Knowledge Distillation in Deep Networks"
authors: [Gaurav Kumar Nayak, Konda Reddy Mopuri, Vaisakh Shaj, R. Venkatesh Babu, Anirban Chakraborty]
year: 2019
venue: "International Conference on Machine Learning 2019 (PMLR 97)"
arxiv: "1905.08114"
summary: Synthesizes a transfer set from the teacher alone, sampling softmax vectors from a Dirichlet whose concentrations come from the teacher's class-similarity matrix; on MNIST the student reaches 98.77% with crafted inputs.
review: draft
---

## What it shows

- A student can be distilled from a teacher with no data sample from the teacher's training distribution and no meta-data extracted from it: the paper synthesizes inputs, called Data Impressions, whose softmax output under the teacher matches a sampled target, and trains the student on them (Sections 1, 3.3 and 3.4).
- The target softmax vectors are sampled from a Dirichlet distribution whose concentration parameter is the row of a class-similarity matrix computed from the weights of the teacher's final layer, normalized to $[0,1]$; the similarity between two classes is the cosine of their template weight vectors (Section 3.2, Eq. (2)).
- On MNIST, a LeNet-5-Half student distilled from a LeNet-5 teacher on 24,000 Data Impressions and no original data reaches 98.77% accuracy, against 98.92% for the same student trained on all 60,000 real images with hard labels and 99.25% for distillation on the original data; the paper calls the result close to full-data distillation relative to the few-data and data-free baselines it compares with, which reach 86.70% and 92.47% (Table 1).
- On Fashion MNIST the student is again close to full-data distillation (79.62% against 89.66%); on CIFAR-10 it is ten points below both hard-label training and full-data distillation (69.56% against 80.04% and 80.08%), and the paper calls the result competitive, not close (Sections 4.2 and 4.3).

## Limits

- The result is empirical, about one setting per dataset: a LeNet-5 / LeNet-5-Half pair on MNIST and Fashion MNIST and a modified AlexNet / AlexNet-Half pair on CIFAR-10, crafted inputs at temperature 20, two scaling factors of the Dirichlet concentration (1.0 and 0.1), augmentation of the crafted inputs, and a finetuning stage on crafted and augmented crafted inputs (appendix 2.1); the transfer-set size is swept from 1% to 80% of the training set (Section 4.4). The paper gives no theorem and no condition on the teacher or the data under which the crafted inputs carry its distinctions.
- The Data Impressions are visually far from real samples of the dataset, though some show visible patterns of the objects they stand for (Section 3.4), and the crafting objective pays no explicit attention to visual detail.