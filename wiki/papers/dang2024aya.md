---
type: paper
title: "Aya Expanse: Combining Research Breakthroughs for a New Multilingual Frontier"
authors: ["John Dang", "Shivalika Singh", "Daniel D'souza", "Arash Ahmadian", "Alejandro Salamanca", "Madeline Smith", "Aidan Peppin", "Sungjin Hong", "Manoj Govindassamy", "Terrence Zhao", "Sandra Kublik", "Meor Amer", "Viraat Aryabumi", "Jon Ander Campos", "Yi-Chern Tan", "Tom Kocmi", "Florian Strub", "Nathan Grinsztajn", "Yannis Flet-Berliac", "Acyr Locatelli", "Hangyu Lin", "Dwarak Talupuru", "Bharat Venkitesh", "David Cairuz", "Bowen Yang", "Tim Chung", "Wei-Yin Ko", "Sylvie Shang Shi", "Amir Shukayev", "Sammie Bae", "Aleksandra Piktus", "Roman Castagné", "Felipe Cruz-Salinas", "Eddie Kim", "Lucas Crawhall-Stein", "Adrien Morisot", "Sudip Roy", "Phil Blunsom", "Ivan Zhang", "Aidan Gomez", "Nick Frosst", "Marzieh Fadaee", "Beyza Ermis", "Ahmet Üstün", "Sara Hooker"]
year: 2024
venue: arXiv preprint
arxiv: "2412.04261"
summary: "Technical report introducing the Aya Expanse family, 8B- and 32B-parameter multilingual instruction-tuned models covering 23 languages, built on the Command series and post-trained by data arbitrage, iterative DPO and model merging."
review: draft
---

## What it shows

- The report introduces the Aya Expanse family, 8B- and 32B-parameter multilingual instruction-tuned language models supporting 23 languages, built upon the Cohere Command series and released with open weights together with the multilingual evaluation dataset m-ArenaHard (Section 1).
- On Arena-Hard-Auto translated into 23 languages, Aya Expanse 8B and 32B outperform the leading open-weight models of their parameter class (Gemma 2, Qwen 2.5, Llama 3.1, Ministral), up to a 76.6% win-rate, and the 32B outperforms Llama 3.1 70B with a 54.0% win-rate (Abstract; Sections 1 and 5).
- The post-training recipe combines multilingual data arbitrage for supervised fine-tuning, multilingual preference optimization by one stage of offline DPO followed by three iterations of online iterative DPO, and model merging by weighted averaging in both stages (Section 2; Section 5.1).
- The 8B model is trained with a maximum context length of 8K and the 32B with 128K; both use SwiGLU activation, RoPE positional embeddings and grouped-query attention (Section 3).

## Limits

- The report names no single base model for either size: it says only that the family is "based on the recent Cohere Command series", and gives no architecture numbers, no pre-training data mixture beyond the 23-language text mixture, and no training hyperparameters (Section 3).
- The evaluations are win-rates against specific baselines with GPT-4o as judge, and the report itself notes the evaluation depends on that judge model (Sections 4 and 5).