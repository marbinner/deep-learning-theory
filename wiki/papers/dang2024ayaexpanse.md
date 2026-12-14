---
type: paper
title: "Aya Expanse: Combining Research Breakthroughs for a New Multilingual Frontier"
authors: ["John Dang", "Shivalika Singh", "Daniel D'souza", "Arash Ahmadian", "Alejandro Salamanca", "Madeline Smith", "Aidan Peppin", "Sungjin Hong", "Manoj Govindassamy", "Terrence Zhao", "Sandra Kublik", "Meor Amer", "Viraat Aryabumi", "Jon Ander Campos", "Yi-Chern Tan", "Tom Kocmi", "Florian Strub", "Nathan Grinsztajn", "Yannis Flet-Berliac", "Acyr Locatelli", "Hangyu Lin", "Dwarak Talupuru", "Bharat Venkitesh", "David Cairuz", "Bowen Yang", "Tim Chung", "Wei-Yin Ko", "Sylvie Shang Shi", "Amir Shukayev", "Sammie Bae", "Aleksandra Piktus", "Roman Castagné", "Felipe Cruz-Salinas", "Eddie Kim", "Lucas Crawhall-Stein", "Adrien Morisot", "Sudip Roy", "Phil Blunsom", "Ivan Zhang", "Aidan Gomez", "Nick Frosst", "Marzieh Fadaee", "Beyza Ermis", "Ahmet Üstün", "Sara Hooker"]
year: 2024
venue: arXiv preprint
arxiv: "2412.04261"
summary: "Technical report introducing Aya Expanse, an open-weight multilingual instruction-tuned model family in 8B and 32B sizes covering 23 languages, built on the Command models."
review: draft
---

## What it shows

- Aya Expanse is a family of multilingual instruction-tuned language models supporting 23 languages, built upon the Cohere Command series and developed by Cohere For AI and Cohere; the 8-billion and 32-billion models are released as open weights (Section 1).
- The post-training recipe has three parts, each built on a paper of the same group: synthetic data generation through data arbitrage for supervised fine-tuning (Section 2.1), preference training that first runs offline and then online iterative DPO for 3 iterations (Section 2.2), and model merging by weighted averaging, applied in both the arbitrage phase and at each iteration of preference training (Section 2.3).
- The 32B model is trained with a maximum context length of 128K; both sizes use SwiGLU, RoPE and grouped-query attention, as the Aya 23 models did, and the instruction fine-tuning uses the chat template of Aryabumi et al. (Section 3).
- On the Arena-Hard-Auto dataset translated into 23 languages, Aya Expanse 8B and 32B outperform leading open-weight models in their parameter classes, and the 32B outperforms Llama 3.1 70B with a 54.0% win-rate (Abstract; Section 5).

## Limits

<!-- What the paper does not show, and any known criticism, with citations. -->