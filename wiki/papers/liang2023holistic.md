---
type: paper
title: "Holistic Evaluation of Language Models"
authors: [Percy Liang, Rishi Bommasani, Tony Lee, Dimitris Tsipras, Dilara Soylu, Michihiro Yasunaga, Yian Zhang, Deepak Narayanan, Yuhuai Wu, Ananya Kumar, Benjamin Newman, Binhang Yuan, Bobby Yan, Ce Zhang, Christian Cosgrove, Christopher D. Manning, Christopher Ré, Diana Acosta-Navas, Drew A. Hudson, Eric Zelikman, Esin Durmus, Faisal Ladhak, Frieda Rong, Hongyu Ren, Huaxiu Yao, Jue Wang, Keshav Santhanam, Laurel Orr, Lucia Zheng, Mert Yuksekgonul, Mirac Suzgun, Nathan Kim, Neel Guha, Niladri Chatterji, Omar Khattab, Peter Henderson, Qian Huang, Ryan Chi, Sang Michael Xie, Shibani Santurkar, Surya Ganguli, Tatsunori Hashimoto, Thomas Icard, Tianyi Zhang, Vishrav Chaudhary, William Wang, Xuechen Li, Yifan Mai, Yuhui Zhang, Yuta Koreeda]
year: 2023
venue: Transactions on Machine Learning Research
arxiv: "2211.09110"
summary: Introduces the benchmark HELM, an evaluation of 30 language models on 16 core scenarios under seven metric categories, with a taxonomy of scenarios and metrics that makes the gaps explicit.
review: draft
---

## What it shows

- HELM: a benchmark that evaluates language models on 16 core scenarios, each measured for up to 7 categories of metrics (accuracy, calibration, robustness, fairness, bias, toxicity, efficiency); of the 112 possible (scenario, metric) pairs it measures 98 (87.5%), plus 7 targeted evaluations over 26 further scenarios.
- Standardization: all 30 models are evaluated with the same 5-shot prompting; before HELM, models were on average evaluated on 17.9% of the core scenarios, and the paper raises this to 96.0%.
- Findings reported include: the instruction-tuned models stand out on accuracy, robustness and fairness — text-davinci-002 performs best on all three and Anthropic-LM v4-s3 is in the top 3 on all three, and they are the only instruction-tuned models evaluated, beyond the much smaller OpenAI model variants; on BBQ the three most accurate models (text-davinci-002 at 89.5%, T0++ (11B) at 48.4%, TNLG v2 (530B) at 44.9%, the only ones above 40%) are the only ones whose biases in ambiguous contexts align with broader social biases; bits-per-byte on The Pile is a poor predictor of downstream accuracy; every model that wins head-to-head accuracy comparisons at a rate well above chance (above 55%) has at least 50B parameters.

## Limits

- The evaluation covers English only, and adapts every model through few-shot prompting (5-shot for the evaluation); the authors leave other adaptation strategies to future work (Sections 1.1 and 2.4).
- Toxicity is measured with the Perspective API, chosen because its limitations are well acknowledged and it has been strenuously analyzed, over newer detectors that are largely unproven (Section 4.8); bias metrics are count-based and the paper notes they can be brittle (Section 4.7).
- The paper states that it has a limited understanding of how contaminated the models are (Section 1.1, Caveats and considerations), and documents the evidence it has in Appendix G.
