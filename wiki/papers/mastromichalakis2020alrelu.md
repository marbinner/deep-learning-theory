---
type: paper
title: "ALReLU: A different approach on Leaky ReLU activation function to improve Neural Networks Performance"
authors: [Stamatis Mastromichalakis]
year: 2020
venue: "arXiv preprint"
arxiv: "2012.07564"
summary: Proposes the absolute leaky ReLU, which takes the absolute value of the leaky ReLU's negative branch, and compares it with ReLU and leaky ReLU on five classification datasets.
review: draft
---

## What it shows

- Leaky ReLU is a rectifier that gives negative inputs a small negative slope instead of zero, with a constant of default value $0.01$; the paper attributes the unit to Maas, Hannun and Ng (2013) (Section 1).
- The proposed absolute leaky ReLU applies the absolute value to the leaky ReLU's negative branch, in place of the negative slope itself, and the paper gives its Keras implementation as `K.maximum(K.abs(alpha * x), x)` with `alpha = 0.01` (Section 2.2, equation 5 and Listing 1).
- On five Kaggle classification datasets with 5-fold or 9-fold cross-validation repeated four times, the absolute leaky ReLU has higher accuracy than ReLU and leaky ReLU on the COVID-19 X-ray dataset ($66.13\%$ against $64.52\%$ and $59.68\%$) and the Parkinson spiral drawing and wave dataset, Spiral Drawings+Waves ($72.73\%$ against $68.18\%$ and $59.09\%$), and it is about equal to both on the histopathologic cancer, Quora insincere questions and Microsoft malware datasets (Section 3, Table 1).

## Limits

The comparison is on five datasets with one network per dataset and reports averages of repeated cross-validation without confidence intervals or a significance test, so it does not establish that the difference on the two datasets is not the variation of the runs. Its subject is the absolute variant; about leaky ReLU it gives the definition and the numbers of one baseline in Table 1, not a study of the unit itself.