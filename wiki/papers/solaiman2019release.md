---
type: paper
title: "Release Strategies and the Social Impacts of Language Models"
authors:
  - "Irene Solaiman"
  - "Miles Brundage"
  - "Jack Clark"
  - "Amanda Askell"
  - "Ariel Herbert-Voss"
  - "Jeff Wu"
  - "Alec Radford"
  - "Gretchen Krueger"
  - "Jong Wook Kim"
  - "Sarah Kreps"
  - "Miles McCain"
  - "Alex Newhouse"
  - "Jason Blazakis"
  - "Kris McGuffie"
  - "Jasmine Wang"
year: 2019
venue: "arXiv preprint"
arxiv: "1908.09203"
summary: OpenAI's report on the staged release of GPT-2 and on the social impacts of language models, which announces the release of the 1.5-billion-parameter model.
review: draft
---

## What it shows

- Describes GPT-2 as a large-scale unsupervised language model that generates coherent paragraphs of text, developed by OpenAI in four variants of 124 million to about 1.5 billion parameters (Overview).
- Reports the staged release: the 124 million parameter model in February 2019, the 355 million parameter model and a dataset of outputs from all four models in May, the 774 million parameter model in August with the first version of the report, and the 1.5 billion parameter model in November 2019 with the updated report (Overview, Section 1, Appendix B).
- Assesses the actors who might misuse the model, finding no evidence of direct misuse in public forums and a decline in discussion of misuse by the mid-May release, and judging the threat from lower-tier actors to be less immediate than first thought (Section 4.2).
- Measures a logistic-regression detector on TF-IDF unigram and bigram features, which detects outputs sampled at temperature 1 with 88% accuracy at 124 million parameters and 74% at 1.5 billion, and Top-K 40 outputs with 97% and 93% accuracy at those sizes, and a fine-tuned RoBERTa classifier, which detects 1.5-billion-parameter output at about 95% accuracy (Section 4.3).
- Reports bias probes on GPT-2 with respect to gender, race, religion and language preference, which find that the model reflects the English text of the Internet on which it was trained (Section 4.4, Appendix C).
- Makes three recommendations for publication norms in AI: build frameworks for navigating tradeoffs, build infrastructure for distributed risk analysis, and build communication channels across organizations (Section 6).

## Limits

- It gives no architecture, training-data construction, optimizer, learning-rate schedule or training-token count; it cites the technical report on GPT-2 (reference [65]) for the February 2019 announcement, and that report gives the architecture and the data.
- It is an OpenAI report on release strategy and social impacts, not a peer-reviewed study of the model, and it was written by the organisation that made the release decisions it describes.
- The detection accuracies depend on the sampling method and on the length of the generated text; nucleus sampling is the hardest to detect, and a fine-tuned adversary can lower the accuracy of a static detector.
