---
type: paper
title: "Qwen2.5-VL Technical Report"
authors: [Shuai Bai, Keqin Chen, Xuejing Liu, Jialin Wang, Wenbin Ge, Sibo Song, Kai Dang, Peng Wang, Shijie Wang, Jun Tang, Humen Zhong, Yuanzhi Zhu, Mingkun Yang, Zhaohai Li, Jianqiang Wan, Pengfei Wang, Wei Ding, Zheren Fu, Yiheng Xu, Jiabo Ye, Xi Zhang, Tianbao Xie, Zesen Cheng, Hang Zhang, Zhibo Yang, Haiyang Xu, Junyang Lin]
year: 2025
venue: "arXiv preprint"
arxiv: "2502.13923"
summary: Introduces the Qwen2.5-VL vision-language models, with a windowed-attention vision encoder, dynamic resolution and frame rate, multimodal rotary position embeddings and 4.1-trillion-token pretraining.
review: draft
---

## What it shows

- Qwen2.5-VL is a series of vision-language models in three sizes, 3B, 7B and 72B, that reads images and video and writes text; each consists of a Qwen2.5 language model, a redesigned vision transformer and a two-layer MLP that merges four adjacent patch features into one token (Section 2.1).
- The vision encoder has 32 layers of width 1,280 with 16 heads and a feed-forward width of 3,456, takes 14-pixel patches, uses window attention of at most 112 by 112 pixels in all but four full-attention layers at indexes 7, 15, 23 and 31, and uses 2D rotary position embeddings, RMSNorm and SwiGLU (Table 1; Section 2.1.1).
- The language model is initialized from the pretrained Qwen2.5 LLM and uses multimodal rotary position embeddings whose temporal component is aligned with absolute time, so that the intervals between temporal IDs carry the pace of a video; dynamic frame-rate sampling extends native dynamic resolution to the temporal dimension (Sections 2.1.2 and 2.1.3).
- Table 1 gives the 72B model a language-model hidden size of 8,192, 80 layers, 8 key and value heads, a head size of 128, a feed-forward width of 29,568, untied embeddings and a vocabulary of 151,646 tokens; the 3B model is the only one with tied embeddings (Table 1).
- Pretraining uses 4.1 trillion tokens in three stages: 1.5 trillion tokens over the vision transformer alone at a sequence length of 8,192, 2 trillion tokens over the vision transformer and the language model at 8,192, and 0.6 trillion tokens at 32,768 (Table 1; Table 2; Section 2.2.2).
- The pretraining data are cleaned web data and synthetic data: image captions, interleaved image-text data, OCR data, visual knowledge, multimodal academic questions, localization data, document parsing data, video descriptions, video localization and agent interaction data (Section 2.2.1).
- Post-training is supervised fine-tuning on about 2 million instruction entries, half text and half multimodal, followed by direct preference optimization, both with the vision transformer frozen (Sections 2.3 and 2.3.4).
- The 72B model scores 70.2 on MMMU, 51.1 on MMMU-Pro, 74.8 on MathVista, 88.4 on MMBench-EN-V1.1, 96.4 on DocVQA, 73.3 on Video-MME without subtitles and 87.1 on ScreenSpot (Tables 3, 5, 8 and 9).

## Limits

- The report gives the model sizes only as 3B, 7B and 72B labels; it states no exact parameter count for any of them.
- It gives no optimizer, learning-rate schedule, batch size or numerical precision of pretraining, and no context length of the released models.
- It gives no release date and no licence.
- It states no placement of the normalization relative to each block and names no residual connection.
- It reports benchmark scores only; it contains no theorem about the models.
- The model card of the released 72B weights, [[qwen2025visioncard]], gives the parameter count (73B, rounded), the licence and the release month, which the report does not state.
