---
type: paper
title: "ImageNet Large Scale Visual Recognition Challenge"
authors: [Olga Russakovsky, Jia Deng, Hao Su, Jonathan Krause, Sanjeev Satheesh, Sean Ma, Zhiheng Huang, Andrej Karpathy, Aditya Khosla, Michael Bernstein, Alexander C. Berg, Li Fei-Fei]
year: 2015
venue: "International Journal of Computer Vision, 115(3), 211–252"
arxiv: "1409.0575"
doi: 10.1007/s11263-015-0816-y
summary: Describes the construction of the ImageNet Large Scale Visual Recognition Challenge dataset and analyses five years of results on image classification, single-object localization and object detection.
review: draft
---

## What it shows

- The paper describes ImageNet, an image dataset of 21,841 WordNet synsets with 14,197,122 annotated images, and the construction of the ILSVRC benchmark from it: the selection of 1000 non-overlapping synsets for image classification, the collection and crowdsourced annotation of the images, and the additional localization and detection annotations (Sections 1.1 and 3).
- It reports the results of the challenge from 2010 to 2014 on image classification, single-object localization and object detection, and compares the accuracy of the best systems with human accuracy (Section 6).

## Limits

- The challenge is run on subsets of ImageNet, of 1000 classes for classification and 200 for detection, and the paper reports no experiment on the full set of 21,841 classes (Sections 2, 3.1.1 and 3.3.1).
- The dataset it describes is the one collected up to August 2014; the paper states the counts as of that date and does not describe later releases (Section 1.1).
