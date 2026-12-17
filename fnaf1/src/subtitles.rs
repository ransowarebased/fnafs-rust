#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubtitleCue {
    pub start: f64,
    pub end: f64,
    pub text: &'static str,
}

const NIGHT_1_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 3.35,
        end: 5.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 9.35,
        end: 11.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 15.35,
        end: 16.75,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 18.90,
        end: 20.85,
        text: "Alô? Alô, alô?",
    },
    SubtitleCue {
        start: 21.75,
        end: 24.35,
        text: "É, eu quis gravar uma mensagem para você",
    },
    SubtitleCue {
        start: 24.65,
        end: 26.95,
        text: "para te ajudar a se adaptar na sua primeira noite.",
    },
    SubtitleCue {
        start: 27.55,
        end: 31.40,
        text: "Na verdade, eu trabalhei nessa sala antes de você.",
    },
    SubtitleCue {
        start: 31.60,
        end: 34.70,
        text: "Estou terminando a minha última semana agora, então...",
    },
    SubtitleCue {
        start: 35.25,
        end: 37.20,
        text: "Eu sei que pode parecer meio assustador,",
    },
    SubtitleCue {
        start: 37.70,
        end: 41.95,
        text: "mas não há com o que se preocupar. Você vai se sair bem.",
    },
    SubtitleCue {
        start: 42.35,
        end: 47.05,
        text: "Então vamos focar só em passar da primeira semana. Certo?",
    },
    SubtitleCue {
        start: 47.35,
        end: 52.60,
        text: "Primeiro, há um aviso introdutório da empresa que preciso ler.",
    },
    SubtitleCue {
        start: 53.05,
        end: 55.50,
        text: "É meio que uma exigência legal, sabe.",
    },
    SubtitleCue {
        start: 55.80,
        end: 58.20,
        text: "\"Bem-vindo à Freddy Fazbear's Pizza,\"",
    },
    SubtitleCue {
        start: 58.80,
        end: 61.60,
        text: "\"um lugar mágico para crianças e adultos,\"",
    },
    SubtitleCue {
        start: 61.90,
        end: 64.10,
        text: "\"onde a fantasia e a diversão ganham vida.\"",
    },
    SubtitleCue {
        start: 64.60,
        end: 68.85,
        text: "\"A Fazbear Entertainment não se responsabiliza por danos a bens ou pessoas.\"",
    },
    SubtitleCue {
        start: 69.10,
        end: 72.25,
        text: "\"Ao constatar dano ou morte, um boletim de pessoa desaparecida\"",
    },
    SubtitleCue {
        start: 72.25,
        end: 75.15,
        text: "\"será registrado em até 90 dias, ou assim que o local for devidamente\"",
    },
    SubtitleCue {
        start: 75.15,
        end: 78.00,
        text: "\"limpo e alvejado, e os carpetes forem substituídos.\"",
    },
    SubtitleCue {
        start: 78.25,
        end: 79.80,
        text: "Blá, blá, blá.",
    },
    SubtitleCue {
        start: 80.10,
        end: 83.40,
        text: "Olha, isso pode soar mal, eu sei,",
    },
    SubtitleCue {
        start: 83.60,
        end: 85.60,
        text: "mas não há mesmo com o que se preocupar.",
    },
    SubtitleCue {
        start: 86.35,
        end: 88.50,
        text: "Os animatrônicos aqui ficam meio excêntricos à noite,",
    },
    SubtitleCue {
        start: 88.75,
        end: 92.65,
        text: "mas eu os culpo? Não.",
    },
    SubtitleCue {
        start: 92.90,
        end: 94.30,
        text: "Se eu fosse obrigado a cantar aquelas músicas bobas",
    },
    SubtitleCue {
        start: 94.65,
        end: 98.25,
        text: "por vinte anos e nunca tomasse banho?",
    },
    SubtitleCue {
        start: 98.50,
        end: 100.70,
        text: "Eu também ficaria um pouco irritado à noite.",
    },
    SubtitleCue {
        start: 101.05,
        end: 104.50,
        text: "Lembre-se: esses personagens têm um lugar especial",
    },
    SubtitleCue {
        start: 104.55,
        end: 108.35,
        text: "no coração das crianças e merecem respeito, certo? Ok.",
    },
    SubtitleCue {
        start: 109.10,
        end: 113.40,
        text: "Então, fique atento: os personagens costumam vagar um pouco.",
    },
    SubtitleCue {
        start: 113.95,
        end: 117.65,
        text: "Eles ficam em um tipo de modo de movimentação livre à noite.",
    },
    SubtitleCue {
        start: 117.85,
        end: 122.05,
        text: "Algo sobre os servos travarem se ficarem desligados por tempo demais.",
    },
    SubtitleCue {
        start: 122.65,
        end: 125.15,
        text: "Eles também podiam andar por aí durante o dia,",
    },
    SubtitleCue {
        start: 125.40,
        end: 127.65,
        text: "mas aí aconteceu a Mordida de '87.",
    },
    SubtitleCue {
        start: 128.40,
        end: 133.85,
        text: "É... É incrível como o corpo humano vive sem o lobo frontal, né?",
    },
    SubtitleCue {
        start: 134.40,
        end: 138.30,
        text: "Sobre a sua segurança, o único risco real para você como vigia noturno,",
    },
    SubtitleCue {
        start: 138.45,
        end: 142.35,
        text: "se houver algum, é o fato de que esses personagens,",
    },
    SubtitleCue {
        start: 142.75,
        end: 147.75,
        text: "se virem você após o expediente, provavelmente não vão reconhecê-lo como pessoa.",
    },
    SubtitleCue {
        start: 148.85,
        end: 153.45,
        text: "É bem provável que vejam você como um endoesqueleto de metal sem fantasia.",
    },
    SubtitleCue {
        start: 153.95,
        end: 157.25,
        text: "Como isso vai contra as regras da Freddy Fazbear's Pizza,",
    },
    SubtitleCue {
        start: 157.55,
        end: 159.30,
        text: "eles provavelmente vão tentar...",
    },
    SubtitleCue {
        start: 159.50,
        end: 164.00,
        text: "enfiar você à força dentro de uma fantasia do Freddy Fazbear.",
    },
    SubtitleCue {
        start: 164.55,
        end: 166.05,
        text: "Bom, isso não seria tão ruim se as fantasias não fossem cheias",
    },
    SubtitleCue {
        start: 166.20,
        end: 171.90,
        text: "de vigas, fios e peças animatrônicas,",
    },
    SubtitleCue {
        start: 172.25,
        end: 174.15,
        text: "principalmente na região do rosto.",
    },
    SubtitleCue {
        start: 174.45,
        end: 180.05,
        text: "Dá para imaginar como ter a cabeça prensada à força dentro de uma delas",
    },
    SubtitleCue {
        start: 180.20,
        end: 181.45,
        text: "pode causar certo desconforto... e morte.",
    },
    SubtitleCue {
        start: 182.35,
        end: 186.45,
        text: "As únicas partes suas que provavelmente veriam a luz do dia de novo",
    },
    SubtitleCue {
        start: 186.55,
        end: 188.20,
        text: "seriam seus olhos e dentes saltando pela máscara, heh.",
    },
    SubtitleCue {
        start: 189.50,
        end: 191.55,
        text: "É, eles não te contam essas coisas quando você assina o contrato.",
    },
    SubtitleCue {
        start: 192.35,
        end: 195.45,
        text: "Mas ei, a primeira noite deve ser moleza. Converso com você amanhã.",
    },
    SubtitleCue {
        start: 195.85,
        end: 200.40,
        text: "Olhe as câmeras e feche as portas só se for absolutamente necessário.",
    },
    SubtitleCue {
        start: 200.90,
        end: 201.95,
        text: "Precisa economizar energia.",
    },
    SubtitleCue {
        start: 202.60,
        end: 203.65,
        text: "Tudo certo, boa noite.",
    },
];

const NIGHT_2_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 3.60,
        end: 5.75,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 9.60,
        end: 11.75,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 15.60,
        end: 17.00,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 18.65,
        end: 20.35,
        text: "Alô? Alô?",
    },
    SubtitleCue {
        start: 20.95,
        end: 25.05,
        text: "Bom, se você está ouvindo isso e chegou ao segundo dia, parabéns!",
    },
    SubtitleCue {
        start: 25.70,
        end: 28.50,
        text: "Eu não vou falar tanto dessa vez,",
    },
    SubtitleCue {
        start: 28.60,
        end: 32.25,
        text: "já que o Freddy e os amigos ficam mais ativos durante a semana.",
    },
    SubtitleCue {
        start: 32.90,
        end: 36.65,
        text: "Pode ser uma boa ideia olhar as câmeras enquanto eu falo,",
    },
    SubtitleCue {
        start: 36.75,
        end: 39.65,
        text: "só para garantir que todos estão no devido lugar, sabe.",
    },
    SubtitleCue {
        start: 40.15,
        end: 44.15,
        text: "Curiosamente, o Freddy em si não sai do palco com muita frequência.",
    },
    SubtitleCue {
        start: 45.10,
        end: 48.90,
        text: "Mas ouvi dizer que ele fica bem mais ativo no escuro,",
    },
    SubtitleCue {
        start: 49.50,
        end: 52.25,
        text: "então, ei, mais um motivo para não ficar sem energia, né?",
    },
    SubtitleCue {
        start: 53.00,
        end: 57.20,
        text: "Também quero reforçar a importância de usar as luzes das portas.",
    },
    SubtitleCue {
        start: 57.45,
        end: 60.50,
        text: "Há pontos cegos na visão das suas câmeras,",
    },
    SubtitleCue {
        start: 60.95,
        end: 64.45,
        text: "e esses pontos cegos ficam bem do lado de fora das suas portas.",
    },
    SubtitleCue {
        start: 64.75,
        end: 66.80,
        text: "Então, se não encontrar algo, ou alguém, nas câmeras,",
    },
    SubtitleCue {
        start: 67.55,
        end: 71.45,
        text: "não deixe de checar as luzes das portas.",
    },
    SubtitleCue {
        start: 71.70,
        end: 75.10,
        text: "Você pode ter só alguns segundos para reagir...",
    },
    SubtitleCue {
        start: 75.55,
        end: 79.25,
        text: "Não que você corra algum perigo, claro. Não estou dizendo isso.",
    },
    SubtitleCue {
        start: 80.25,
        end: 84.80,
        text: "Além disso, dê uma olhada na cortina da Pirate Cove de vez em quando.",
    },
    SubtitleCue {
        start: 85.35,
        end: 88.00,
        text: "O personagem de lá parece único:",
    },
    SubtitleCue {
        start: 88.25,
        end: 91.85,
        text: "ele fica mais ativo se as câmeras ficarem desligadas por muito tempo.",
    },
    SubtitleCue {
        start: 92.35,
        end: 95.20,
        text: "Acho que ele não gosta de ser observado. Sei lá.",
    },
    SubtitleCue {
        start: 95.50,
        end: 99.85,
        text: "Enfim, você deve estar com tudo sob controle! Falo com você em breve.",
    },
];

const NIGHT_3_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 5.25,
        end: 7.35,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 11.25,
        end: 13.35,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 17.25,
        end: 18.65,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 19.65,
        end: 22.15,
        text: "Alô, alô? Ei, você está indo muito bem!",
    },
    SubtitleCue {
        start: 22.60,
        end: 24.50,
        text: "A maioria das pessoas não dura tanto tempo.",
    },
    SubtitleCue {
        start: 25.05,
        end: 29.65,
        text: "Quer dizer, normalmente elas seguem para outras coisas a essa altura.",
    },
    SubtitleCue {
        start: 29.90,
        end: 33.40,
        text: "Não estou dizendo que morreram. Não foi isso que eu quis dizer.",
    },
    SubtitleCue {
        start: 34.00,
        end: 37.00,
        text: "Enfim, é melhor eu não tomar muito do seu tempo.",
    },
    SubtitleCue {
        start: 37.30,
        end: 39.15,
        text: "As coisas começam a ficar sérias esta noite.",
    },
    SubtitleCue {
        start: 39.65,
        end: 42.45,
        text: "Ei, escuta, eu tive uma ideia:",
    },
    SubtitleCue {
        start: 42.65,
        end: 47.20,
        text: "se você for pego e quiser evitar ser enfiado em uma fantasia do Freddy,",
    },
    SubtitleCue {
        start: 47.65,
        end: 49.15,
        text: "tente se fingir de morto! Sabe, fique mole.",
    },
    SubtitleCue {
        start: 49.55,
        end: 55.25,
        text: "Aí há uma chance de eles acharem que você é uma fantasia vazia.",
    },
    SubtitleCue {
        start: 56.20,
        end: 59.40,
        text: "Por outro lado, se acharem que é uma fantasia vazia,",
    },
    SubtitleCue {
        start: 59.75,
        end: 61.60,
        text: "podem tentar... enfiar um esqueleto de metal em você.",
    },
    SubtitleCue {
        start: 62.25,
        end: 63.20,
        text: "Como será que isso funcionaria?",
    },
    SubtitleCue {
        start: 63.90,
        end: 68.65,
        text: "É, deixa pra lá, esquece isso. É melhor simplesmente não ser pego.",
    },
    SubtitleCue {
        start: 69.05,
        end: 72.40,
        text: "Certo, vou deixar você trabalhar. A gente se vê do outro lado!",
    },
];

const NIGHT_4_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 3.35,
        end: 5.45,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 9.35,
        end: 11.45,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 15.35,
        end: 16.70,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 17.60,
        end: 20.65,
        text: "Alô, alô? Ei! Ei, uau, quarto dia.",
    },
    SubtitleCue {
        start: 21.00,
        end: 23.00,
        text: "Eu sabia que você conseguiria.",
    },
    SubtitleCue {
        start: 23.30,
        end: 26.95,
        text: "Ei, escuta, talvez eu não esteja aqui para mandar mensagem amanhã.",
    },
    SubtitleCue {
        start: 27.35,
        end: 28.30,
        text: "[batidas fortes na porta]",
    },
    SubtitleCue {
        start: 28.40,
        end: 29.95,
        text: "Tem sido uma noite difícil aqui para mim.",
    },
    SubtitleCue {
        start: 30.50,
        end: 35.80,
        text: "Meio que fico feliz por ter gravado minhas mensagens quando gravei.",
    },
    SubtitleCue {
        start: 36.00,
        end: 37.75,
        text: "Ei, me faz um favor.",
    },
    SubtitleCue {
        start: 38.00,
        end: 41.60,
        text: "Talvez um dia você possa checar aquelas fantasias nos fundos?",
    },
    SubtitleCue {
        start: 41.90,
        end: 46.40,
        text: "Vou tentar aguentar até alguém ir lá conferir.",
    },
    SubtitleCue {
        start: 46.85,
        end: 48.25,
        text: "Talvez não seja tão ruim.",
    },
    SubtitleCue {
        start: 49.10,
        end: 51.90,
        text: "Eu sempre quis saber o que havia dentro daquelas cabeças vazias lá atrás.",
    },
    SubtitleCue {
        start: 52.35,
        end: 54.50,
        text: "[melodia do Freddy tocando] Sabe...",
    },
    SubtitleCue {
        start: 54.55,
        end: 57.15,
        text: "[gemidos e passos pesados se aproximando]",
    },
    SubtitleCue {
        start: 57.20,
        end: 58.15,
        text: "Ah, não...",
    },
    SubtitleCue {
        start: 58.20,
        end: 60.88,
        text: "[grito estridente — ligação encerrada]",
    },
];

const NIGHT_5_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 3.90,
        end: 5.95,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 9.90,
        end: 11.95,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 15.90,
        end: 17.05,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 17.15,
        end: 23.50,
        text: "[voz robótica distorcida e estática]",
    },
    SubtitleCue {
        start: 23.55,
        end: 30.00,
        text: "[áudio gravemente distorcido e incompreensível]",
    },
    SubtitleCue {
        start: 30.05,
        end: 35.98,
        text: "[sussurros metálicos distorcidos — ligação encerrada]",
    },
];

fn cues_for_night(night: u8) -> &'static [SubtitleCue] {
    match night {
        1 => NIGHT_1_CUES,
        2 => NIGHT_2_CUES,
        3 => NIGHT_3_CUES,
        4 => NIGHT_4_CUES,
        5 => NIGHT_5_CUES,
        _ => &[],
    }
}

pub fn cue_at(night: u8, elapsed: f64) -> Option<&'static str> {
    if !elapsed.is_finite() || elapsed < 0.0 {
        return None;
    }
    let cues = cues_for_night(night);
    let idx = cues.partition_point(|cue| cue.start <= elapsed);
    if idx == 0 {
        return None;
    }
    let cue = &cues[idx - 1];
    if elapsed < cue.end {
        Some(cue.text)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIGHT_DURATIONS: [(u8, f64); 5] = [
        (1, 206.611),
        (2, 103.515),
        (3, 75.418),
        (4, 65.109),
        (5, 37.407),
    ];

    #[test]
    fn cues_are_ordered_non_overlapping_and_within_duration() {
        for &(night, duration) in &NIGHT_DURATIONS {
            let cues = cues_for_night(night);
            assert!(!cues.is_empty(), "night {night} should have cues");
            let mut prev_end = 0.0_f64;
            for (idx, cue) in cues.iter().enumerate() {
                assert!(
                    cue.start.is_finite() && cue.end.is_finite(),
                    "night {night} cue {idx} must have finite timestamps"
                );
                assert!(
                    cue.start >= 0.0,
                    "night {night} cue {idx} start {} < 0",
                    cue.start
                );
                assert!(
                    cue.start < cue.end,
                    "night {night} cue {idx} start {} >= end {}",
                    cue.start,
                    cue.end
                );
                assert!(
                    cue.start >= prev_end,
                    "night {night} cue {idx} overlaps previous cue ({} < {prev_end})",
                    cue.start
                );
                assert!(
                    cue.end <= duration,
                    "night {night} cue {idx} end {} exceeds duration {duration}",
                    cue.end
                );
                assert!(
                    !cue.text.trim().is_empty(),
                    "night {night} cue {idx} text must not be empty"
                );
                let char_count = cue.text.chars().count();
                assert!(
                    char_count <= 90,
                    "night {night} cue {idx} too long ({char_count} chars): {}",
                    cue.text
                );
                assert_eq!(cue_at(night, cue.start), Some(cue.text));
                let mid = 0.5 * (cue.start + cue.end);
                assert_eq!(cue_at(night, mid), Some(cue.text));
                prev_end = cue.end;
            }
        }
    }

    #[test]
    fn out_of_range_nights_and_invalid_times_return_none() {
        for invalid_night in [0_u8, 6, 7, 255] {
            assert!(cues_for_night(invalid_night).is_empty());
            assert_eq!(cue_at(invalid_night, 0.0), None);
            assert_eq!(cue_at(invalid_night, 20.0), None);
        }

        for &(night, duration) in &NIGHT_DURATIONS {
            assert_eq!(cue_at(night, -0.001), None);
            assert_eq!(cue_at(night, -10.0), None);
            assert_eq!(cue_at(night, f64::NAN), None);
            assert_eq!(cue_at(night, f64::INFINITY), None);
            assert_eq!(cue_at(night, f64::NEG_INFINITY), None);
            assert_eq!(cue_at(night, 0.0), None);
            assert_eq!(cue_at(night, duration), None);
            assert_eq!(cue_at(night, duration + 1.0), None);
        }
    }

    #[test]
    fn half_open_boundary_handles_adjacent_cues() {
        let cue_a = NIGHT_1_CUES
            .windows(2)
            .find(|w| (w[0].end - w[1].start).abs() < 1e-9)
            .expect("Night 1 should have adjacent cues from split legal notice");
        assert_eq!(cue_at(1, cue_a[0].end), Some(cue_a[1].text));
        assert_eq!(cue_at(1, cue_a[0].end - 0.001), Some(cue_a[0].text));
    }

    #[test]
    fn print_cue_counts() {
        for night in 1..=5 {
            assert!(!cues_for_night(night).is_empty());
        }
    }
}
