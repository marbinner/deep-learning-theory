---
type: paper
title: "Places: An Image Database for Deep Scene Understanding"
authors: [Bolei Zhou, Aditya Khosla, Agata Lapedriza, Antonio Torralba, Aude Oliva]
year: 2016
venue: arXiv preprint
arxiv: "1610.02055"
summary: "Describes the Places Database of 10 million scene photographs and the two 365-category benchmarks Places365-Standard and Places365-Challenge, with baseline convolutional networks trained on Places365-Standard."
review: draft
---

## What it shows

- The Places Database holds 10,624,928 images in 434 place categories. It was built in four steps: images were downloaded from search engines with scene categories and adjectives, labelled in two rounds of crowdsourcing, the remaining pool was ranked by a trained classifier so that the crowd labelled the most confident images, and a fourth round separated the categories with shared content (Sections II-A to II-B4).
- From those 434 categories the paper selects the 365 with more than 4,000 images each to form Places365-Standard and Places365-Challenge (Section II-C1). Places365-Standard has 1,803,460 training images, between 3,068 and 5,000 per class, a validation set of 50 images per class and a test set of 900 images per class; Places365-Challenge has the same categories, validation and test sets and 8 million training images (Section II-C1).
- Baseline convolutional networks — AlexNet, GoogLeNet and VGG trained from scratch, and a fine-tuned ResNet152 — are trained on Places365-Standard, and their top-1 and top-5 accuracy on its validation and test sets is reported (Table II). Their deep features are also compared with those of ImageNet-trained networks on eight scene and object benchmarks (Table III).
- A relative measure of dataset diversity, inspired by the Simpson index, is defined and measured on the 88 scene categories common to Places, ImageNet and SUN (Section II-C2).

## Limits

- The paper is an arXiv preprint: the record of arXiv:1610.02055 gives no journal reference.
- The 434 categories descend from the SUN database's list of scene categories, with 46 synonym pairs merged; the 365 are those of the 434 with more than 4,000 images each (Sections II-A, II-B4 and II-C1).
- The paper notes that for many scene categories top-1 accuracy might be an ill-defined measure, because an environment is inherently described by several labels (Section III-A).
- It states no fixed size of an input image, only that the downloaded images are colour images of at least $200 \times 200$ pixels (Section II-B1).
