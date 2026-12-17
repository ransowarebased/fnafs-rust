#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubtitleCue {
    pub start: f64,
    pub end: f64,
    pub text: &'static str,
}

const NIGHT_1_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 1.20,
        end: 2.15,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 3.60,
        end: 4.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 6.00,
        end: 6.85,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 7.84,
        end: 8.62,
        text: "Alô?",
    },
    SubtitleCue {
        start: 9.06,
        end: 9.96,
        text: "Alô, alô?",
    },
    SubtitleCue {
        start: 10.54,
        end: 13.62,
        text: "Olá e bem-vindo ao seu novo emprego de verão",
    },
    SubtitleCue {
        start: 13.88,
        end: 16.70,
        text: "na nova e melhorada Freddy Fazbear's Pizza.",
    },
    SubtitleCue {
        start: 17.34,
        end: 19.78,
        text: "Estou aqui para explicar algumas das coisas",
    },
    SubtitleCue {
        start: 19.84,
        end: 21.90,
        text: "que você pode esperar ver na sua primeira semana aqui",
    },
    SubtitleCue {
        start: 22.12,
        end: 25.34,
        text: "e ajudar você a começar nessa nova e empolgante carreira.",
    },
    SubtitleCue {
        start: 26.02,
        end: 28.84,
        text: "Agora, quero que você esqueça tudo o que possa ter ouvido",
    },
    SubtitleCue {
        start: 29.32,
        end: 31.10,
        text: "sobre a antiga unidade, sabe.",
    },
    SubtitleCue {
        start: 31.44,
        end: 35.20,
        text: "Algumas pessoas ainda têm uma impressão negativa da empresa.",
    },
    SubtitleCue {
        start: 36.86,
        end: 40.32,
        text: "Aquele restaurante antigo ficou meio abandonado por um bom tempo,",
    },
    SubtitleCue {
        start: 40.38,
        end: 42.25,
        text: "mas quero tranquilizar você:",
    },
    SubtitleCue {
        start: 42.90,
        end: 46.70,
        text: "a Fazbear Entertainment preza pela diversão em família e, acima de tudo, segurança.",
    },
    SubtitleCue {
        start: 47.64,
        end: 50.10,
        text: "Gastaram uma pequena fortuna nesses novos animatrônicos:",
    },
    SubtitleCue {
        start: 51.08,
        end: 52.25,
        text: "reconhecimento facial,",
    },
    SubtitleCue {
        start: 52.76,
        end: 53.96,
        text: "mobilidade avançada,",
    },
    SubtitleCue {
        start: 54.42,
        end: 56.24,
        text: "eles até andam por aí durante o dia!",
    },
    SubtitleCue {
        start: 56.90,
        end: 57.60,
        text: "Não é legal?",
    },
    SubtitleCue {
        start: 57.95,
        end: 58.35,
        text: "[limpa a garganta]",
    },
    SubtitleCue {
        start: 58.56,
        end: 59.76,
        text: "Mas o mais importante:",
    },
    SubtitleCue {
        start: 60.58,
        end: 63.75,
        text: "todos são ligados a um banco de dados criminal,",
    },
    SubtitleCue {
        start: 64.04,
        end: 65.62,
        text: "então detectam um criminoso a quilômetros.",
    },
    SubtitleCue {
        start: 66.08,
        end: 67.86,
        text: "Poxa, devíamos pagá-los para vigiar você.",
    },
    SubtitleCue {
        start: 68.34,
        end: 71.48,
        text: "Dito isso, nenhum sistema novo vem sem suas...",
    },
    SubtitleCue {
        start: 72.02,
        end: 72.42,
        text: "falhas.",
    },
    SubtitleCue {
        start: 74.16,
        end: 76.28,
        text: "Você é só o segundo vigia a trabalhar nessa unidade.",
    },
    SubtitleCue {
        start: 76.72,
        end: 78.32,
        text: "O primeiro cara terminou a semana dele,",
    },
    SubtitleCue {
        start: 78.62,
        end: 80.85,
        text: "mas reclamou das... condições.",
    },
    SubtitleCue {
        start: 81.44,
        end: 83.38,
        text: "Nós o transferimos para o turno do dia,",
    },
    SubtitleCue {
        start: 83.90,
        end: 85.32,
        text: "então, ei, sorte a sua, né?",
    },
    SubtitleCue {
        start: 85.88,
        end: 87.75,
        text: "Ele demonstrou preocupação principalmente",
    },
    SubtitleCue {
        start: 87.80,
        end: 90.05,
        text: "porque certos personagens pareciam se mexer à noite,",
    },
    SubtitleCue {
        start: 90.50,
        end: 92.18,
        text: "e até tentaram entrar na sala dele.",
    },
    SubtitleCue {
        start: 92.84,
        end: 95.22,
        text: "Pelo que sabemos, isso deveria ser impossível.",
    },
    SubtitleCue {
        start: 95.54,
        end: 97.86,
        text: "Esse restaurante deveria ser o lugar mais seguro da Terra.",
    },
    SubtitleCue {
        start: 98.36,
        end: 101.36,
        text: "Embora nossos engenheiros não tenham explicação para isso,",
    },
    SubtitleCue {
        start: 101.84,
        end: 103.38,
        text: "a teoria atual é que...",
    },
    SubtitleCue {
        start: 104.02,
        end: 106.60,
        text: "os robôs nunca receberam um \"modo noturno\" adequado.",
    },
    SubtitleCue {
        start: 107.10,
        end: 108.44,
        text: "Então, quando fica silencioso,",
    },
    SubtitleCue {
        start: 108.80,
        end: 110.22,
        text: "eles acham que estão na sala errada",
    },
    SubtitleCue {
        start: 110.60,
        end: 113.86,
        text: "e vão procurar onde estão as pessoas; nesse caso,",
    },
    SubtitleCue {
        start: 114.28,
        end: 115.02,
        text: "é a sua sala.",
    },
    SubtitleCue {
        start: 116.00,
        end: 117.58,
        text: "Então nossa solução temporária é esta:",
    },
    SubtitleCue {
        start: 118.20,
        end: 121.16,
        text: "há uma caixa de música perto do Balcão de Prêmios,",
    },
    SubtitleCue {
        start: 121.46,
        end: 122.66,
        text: "adaptada para receber corda remotamente.",
    },
    SubtitleCue {
        start: 123.08,
        end: 124.76,
        text: "Então, de vez em quando,",
    },
    SubtitleCue {
        start: 125.14,
        end: 128.76,
        text: "mude para a câmera do Balcão de Prêmios e dê corda por alguns segundos.",
    },
    SubtitleCue {
        start: 129.52,
        end: 132.32,
        text: "Não parece afetar todos os animatrônicos, mas afeta...",
    },
    SubtitleCue {
        start: 133.32,
        end: 133.88,
        text: "um deles.",
    },
    SubtitleCue {
        start: 136.62,
        end: 141.05,
        text: "E quanto ao resto deles, temos uma solução ainda mais fácil.",
    },
    SubtitleCue {
        start: 141.28,
        end: 142.32,
        text: "Veja, pode haver uma pequena falha no sistema,",
    },
    SubtitleCue {
        start: 142.42,
        end: 146.65,
        text: "algo sobre os robôs verem você como um endoesqueleto sem fantasia",
    },
    SubtitleCue {
        start: 146.75,
        end: 148.35,
        text: "e quererem enfiar você em uma.",
    },
    SubtitleCue {
        start: 148.94,
        end: 150.40,
        text: "Então, ei, nós te demos",
    },
    SubtitleCue {
        start: 150.66,
        end: 152.26,
        text: "uma cabeça vazia do Freddy Fazbear!",
    },
    SubtitleCue {
        start: 152.62,
        end: 153.55,
        text: "Problema resolvido!",
    },
    SubtitleCue {
        start: 153.72,
        end: 156.65,
        text: "Você pode colocá-la a qualquer hora e deixar pelo tempo que quiser.",
    },
    SubtitleCue {
        start: 157.04,
        end: 159.75,
        text: "Com o tempo, qualquer um que entrar vai acabar saindo.",
    },
    SubtitleCue {
        start: 160.36,
        end: 165.15,
        text: "Outra coisa que vale mencionar é o design moderno e peculiar do prédio.",
    },
    SubtitleCue {
        start: 165.46,
        end: 168.20,
        text: "Deve ter notado que não há portas para fechar, heh.",
    },
    SubtitleCue {
        start: 168.66,
        end: 170.06,
        text: "Mas ei, você tem uma luz!",
    },
    SubtitleCue {
        start: 170.48,
        end: 172.70,
        text: "E mesmo que a sua lanterna possa ficar sem bateria,",
    },
    SubtitleCue {
        start: 172.96,
        end: 173.88,
        text: "o prédio não fica.",
    },
    SubtitleCue {
        start: 174.30,
        end: 176.25,
        text: "Não se preocupe com o lugar ficar no escuro.",
    },
    SubtitleCue {
        start: 176.96,
        end: 177.88,
        text: "Bom, acho que é isso.",
    },
    SubtitleCue {
        start: 178.20,
        end: 179.22,
        text: "Você deve ficar tranquilo.",
    },
    SubtitleCue {
        start: 179.64,
        end: 182.15,
        text: "Cheque as luzes, ponha a cabeça do Freddy se precisar,",
    },
    SubtitleCue {
        start: 182.58,
        end: 184.32,
        text: "mantenha a caixa de música com corda,",
    },
    SubtitleCue {
        start: 184.56,
        end: 185.12,
        text: "moleza.",
    },
    SubtitleCue {
        start: 185.64,
        end: 187.40,
        text: "Tenha uma boa noite, e falo com você amanhã.",
    },
];

const NIGHT_2_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 1.20,
        end: 2.15,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 3.60,
        end: 4.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 6.00,
        end: 6.85,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 8.04,
        end: 9.58,
        text: "Alô? Alô?",
    },
    SubtitleCue {
        start: 10.04,
        end: 13.98,
        text: "Viu? Eu disse que a sua primeira noite não seria problema! Você é natural!",
    },
    SubtitleCue {
        start: 15.06,
        end: 17.54,
        text: "A essa altura, você já deve ter notado os modelos antigos",
    },
    SubtitleCue {
        start: 18.06,
        end: 19.22,
        text: "na sala dos fundos.",
    },
    SubtitleCue {
        start: 19.48,
        end: 23.58,
        text: "Aqueles são da unidade anterior, e agora só os usamos para peças.",
    },
    SubtitleCue {
        start: 24.12,
        end: 25.82,
        text: "A ideia inicial era consertá-los.",
    },
    SubtitleCue {
        start: 27.04,
        end: 29.90,
        text: "Até começaram a adaptá-los com parte da tecnologia nova,",
    },
    SubtitleCue {
        start: 30.44,
        end: 32.06,
        text: "mas eles eram muito feios, sabe?",
    },
    SubtitleCue {
        start: 32.52,
        end: 34.88,
        text: "E o cheiro... eca.",
    },
    SubtitleCue {
        start: 35.22,
        end: 37.76,
        text: "Então a empresa decidiu seguir uma direção totalmente nova",
    },
    SubtitleCue {
        start: 38.18,
        end: 39.88,
        text: "e deixá-los super amigáveis para as crianças.",
    },
    SubtitleCue {
        start: 40.38,
        end: 43.08,
        text: "Aqueles modelos antigos não deveriam conseguir andar por aí,",
    },
    SubtitleCue {
        start: 43.50,
        end: 44.48,
        text: "mas se andarem,",
    },
    SubtitleCue {
        start: 44.74,
        end: 48.12,
        text: "aquele truque da cabeça do Freddy deve funcionar neles também, então tanto faz.",
    },
    SubtitleCue {
        start: 50.46,
        end: 52.15,
        text: "Eu adorava os personagens antigos.",
    },
    SubtitleCue {
        start: 52.44,
        end: 54.45,
        text: "Você chegou a ver o Foxy, o Pirata?",
    },
    SubtitleCue {
        start: 54.96,
        end: 55.95,
        text: "Espera, o Foxy...",
    },
    SubtitleCue {
        start: 56.34,
        end: 58.40,
        text: "Ah, sim, o Foxy! Ei, escuta:",
    },
    SubtitleCue {
        start: 58.76,
        end: 61.18,
        text: "aquele lá sempre foi meio nervoso.",
    },
    SubtitleCue {
        start: 62.02,
        end: 65.18,
        text: "Não tenho certeza se o truque da cabeça do Freddy vai funcionar no Foxy.",
    },
    SubtitleCue {
        start: 65.56,
        end: 68.14,
        text: "Se por algum motivo ele ativar durante a noite",
    },
    SubtitleCue {
        start: 68.66,
        end: 70.98,
        text: "e você o vir parado lá no fundo do corredor,",
    },
    SubtitleCue {
        start: 71.28,
        end: 74.08,
        text: "apenas pisque a luz nele de vez em quando.",
    },
    SubtitleCue {
        start: 74.66,
        end: 77.60,
        text: "Os modelos antigos sempre ficavam desorientados com luzes fortes.",
    },
    SubtitleCue {
        start: 78.06,
        end: 80.48,
        text: "Isso causava um reinício no sistema, ou algo assim.",
    },
    SubtitleCue {
        start: 81.24,
        end: 85.98,
        text: "Pensando bem, talvez valha testar isso em qualquer sala com algo indesejável.",
    },
    SubtitleCue {
        start: 87.08,
        end: 88.78,
        text: "Pode segurá-los no lugar por alguns segundos.",
    },
    SubtitleCue {
        start: 89.76,
        end: 92.40,
        text: "Essa falha pode ter passado para os modelos mais novos também.",
    },
    SubtitleCue {
        start: 93.18,
        end: 94.08,
        text: "Mais uma coisa:",
    },
    SubtitleCue {
        start: 94.48,
        end: 95.78,
        text: "não se esqueça da caixa de música.",
    },
    SubtitleCue {
        start: 96.38,
        end: 98.84,
        text: "Vou ser sincero, nunca gostei daquela coisa de marionete.",
    },
    SubtitleCue {
        start: 99.38,
        end: 102.70,
        text: "Ela está sempre... pensando, e pode ir para qualquer lugar.",
    },
    SubtitleCue {
        start: 103.22,
        end: 106.08,
        text: "Não acho que a máscara do Freddy vá enganá-la, então apenas...",
    },
    SubtitleCue {
        start: 106.34,
        end: 108.16,
        text: "não se esqueça da caixa de música.",
    },
    SubtitleCue {
        start: 108.96,
        end: 111.30,
        text: "Enfim, tenho certeza de que não será problema.",
    },
    SubtitleCue {
        start: 111.60,
        end: 113.60,
        text: "Tenha uma boa noite, e falo com você amanhã.",
    },
];

const NIGHT_3_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 1.20,
        end: 2.15,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 3.60,
        end: 4.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 6.00,
        end: 6.85,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 8.54,
        end: 9.78,
        text: "Alô, alô?",
    },
    SubtitleCue {
        start: 10.16,
        end: 12.30,
        text: "Viu? Eu disse que você não teria problemas!",
    },
    SubtitleCue {
        start: 12.68,
        end: 15.10,
        text: "O Foxy chegou a aparecer no corredor?",
    },
    SubtitleCue {
        start: 15.66,
        end: 17.68,
        text: "Provavelmente não. Eu só estava curioso.",
    },
    SubtitleCue {
        start: 18.22,
        end: 20.55,
        text: "Como eu disse, ele sempre foi o meu favorito.",
    },
    SubtitleCue {
        start: 21.04,
        end: 23.00,
        text: "Eles tentaram refazer o Foxy, sabe.",
    },
    SubtitleCue {
        start: 23.32,
        end: 25.44,
        text: "Acharam que o primeiro era assustador demais,",
    },
    SubtitleCue {
        start: 25.72,
        end: 29.90,
        text: "então o redesenharam para ser mais infantil e o puseram na Kids' Cove.",
    },
    SubtitleCue {
        start: 30.56,
        end: 32.74,
        text: "Para entreter as crianças pequenas, sabe.",
    },
    SubtitleCue {
        start: 33.32,
        end: 36.18,
        text: "Mas as crianças hoje em dia não param quietas.",
    },
    SubtitleCue {
        start: 36.94,
        end: 40.64,
        text: "A equipe literalmente tinha que remontar o Foxy no fim de todo turno.",
    },
    SubtitleCue {
        start: 41.30,
        end: 43.72,
        text: "Então acabaram desistindo e o deixaram como uma atração",
    },
    SubtitleCue {
        start: 44.28,
        end: 46.52,
        text: "de \"desmontar e montar de novo\".",
    },
    SubtitleCue {
        start: 47.18,
        end: 48.70,
        text: "Agora ele é só um monte de peças.",
    },
    SubtitleCue {
        start: 49.36,
        end: 52.22,
        text: "Acho que os funcionários o chamam só de \"Mangle\".",
    },
    SubtitleCue {
        start: 53.68,
        end: 54.72,
        text: "Ah, ei, antes de eu ir,",
    },
    SubtitleCue {
        start: 54.76,
        end: 58.25,
        text: "queria tranquilizar você sobre quaisquer boatos que tenha ouvido ultimamente.",
    },
    SubtitleCue {
        start: 58.64,
        end: 62.48,
        text: "Sabe como essas histórias locais vêm e vão e raramente significam algo.",
    },
    SubtitleCue {
        start: 62.90,
        end: 64.48,
        text: "Posso garantir pessoalmente",
    },
    SubtitleCue {
        start: 65.20,
        end: 66.86,
        text: "que o que quer que esteja acontecendo lá fora,",
    },
    SubtitleCue {
        start: 67.32,
        end: 68.94,
        text: "por mais trágico que seja,",
    },
    SubtitleCue {
        start: 69.30,
        end: 71.10,
        text: "não tem nada a ver com o nosso estabelecimento.",
    },
    SubtitleCue {
        start: 71.40,
        end: 73.70,
        text: "É tudo só boato e especulação,",
    },
    SubtitleCue {
        start: 74.04,
        end: 75.72,
        text: "gente tentando ganhar dinheiro fácil, sabe.",
    },
    SubtitleCue {
        start: 76.08,
        end: 78.06,
        text: "Nosso vigia do turno do dia não relatou nada incomum,",
    },
    SubtitleCue {
        start: 78.36,
        end: 81.14,
        text: "e ele fica de guarda da abertura até o fechamento.",
    },
    SubtitleCue {
        start: 81.80,
        end: 82.72,
        text: "Certo, bom, enfim,",
    },
    SubtitleCue {
        start: 82.98,
        end: 84.62,
        text: "aguente firme e eu falo com você amanhã.",
    },
];

const NIGHT_4_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 1.20,
        end: 2.15,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 3.60,
        end: 4.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 6.00,
        end: 6.85,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 8.70,
        end: 9.60,
        text: "Alô? Alô?",
    },
    SubtitleCue {
        start: 10.00,
        end: 11.44,
        text: "Ei, quarta noite!",
    },
    SubtitleCue {
        start: 11.72,
        end: 12.96,
        text: "Eu disse que você pegaria o jeito!",
    },
    SubtitleCue {
        start: 13.36,
        end: 15.68,
        text: "Certo, então, só para te atualizar,",
    },
    SubtitleCue {
        start: 15.98,
        end: 18.45,
        text: "há meio que uma investigação em andamento.",
    },
    SubtitleCue {
        start: 18.50,
        end: 20.95,
        text: "Talvez tenhamos que fechar por alguns dias,",
    },
    SubtitleCue {
        start: 21.35,
        end: 22.75,
        text: "não sei.",
    },
    SubtitleCue {
        start: 23.22,
        end: 24.82,
        text: "Mas quero ressaltar",
    },
    SubtitleCue {
        start: 25.06,
        end: 26.74,
        text: "que isso é realmente só uma precaução.",
    },
    SubtitleCue {
        start: 27.18,
        end: 29.70,
        text: "A Fazbear Entertainment nega qualquer irregularidade.",
    },
    SubtitleCue {
        start: 30.32,
        end: 31.60,
        text: "Essas coisas acontecem às vezes.",
    },
    SubtitleCue {
        start: 32.46,
        end: 34.50,
        text: "Tudo vai se resolver em alguns dias.",
    },
    SubtitleCue {
        start: 34.94,
        end: 37.52,
        text: "Apenas fique de olho nas coisas e eu te mantenho informado.",
    },
    SubtitleCue {
        start: 38.02,
        end: 39.60,
        text: "Só um aviso rápido, porém:",
    },
    SubtitleCue {
        start: 40.02,
        end: 44.42,
        text: "tente evitar contato visual com os animatrônicos hoje à noite, se puder.",
    },
    SubtitleCue {
        start: 44.86,
        end: 48.22,
        text: "Alguém pode ter mexido no sistema de reconhecimento facial deles,",
    },
    SubtitleCue {
        start: 48.48,
        end: 49.25,
        text: "não temos certeza.",
    },
    SubtitleCue {
        start: 49.62,
        end: 52.26,
        text: "Mas os personagens têm agido de forma muito estranha,",
    },
    SubtitleCue {
        start: 52.48,
        end: 53.95,
        text: "quase agressivos com a equipe.",
    },
    SubtitleCue {
        start: 54.40,
        end: 56.45,
        text: "Eles interagem bem com as crianças,",
    },
    SubtitleCue {
        start: 56.50,
        end: 58.25,
        text: "mas quando encontram um adulto, eles apenas...",
    },
    SubtitleCue {
        start: 59.36,
        end: 59.82,
        text: "encaram.",
    },
    SubtitleCue {
        start: 60.44,
        end: 62.58,
        text: "Enfim, aguente firme, tudo isso vai passar.",
    },
    SubtitleCue {
        start: 62.88,
        end: 63.34,
        text: "Boa noite.",
    },
];

const NIGHT_5_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 1.20,
        end: 2.15,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 3.60,
        end: 4.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 6.00,
        end: 6.85,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 8.90,
        end: 9.72,
        text: "Alô, alô?",
    },
    SubtitleCue {
        start: 9.96,
        end: 11.48,
        text: "Ei, bom trabalho, quinta noite!",
    },
    SubtitleCue {
        start: 11.88,
        end: 15.04,
        text: "Ei, fique bem atento às coisas hoje à noite, certo?",
    },
    SubtitleCue {
        start: 15.46,
        end: 17.84,
        text: "Pelo que entendi, o prédio está em confinamento,",
    },
    SubtitleCue {
        start: 18.82,
        end: 20.50,
        text: "ninguém pode entrar nem sair, sabe,",
    },
    SubtitleCue {
        start: 20.98,
        end: 22.14,
        text: "principalmente envolvendo...",
    },
    SubtitleCue {
        start: 22.48,
        end: 23.68,
        text: "ex-funcionários.",
    },
    SubtitleCue {
        start: 25.12,
        end: 27.62,
        text: "Quando tudo se resolver, talvez possamos mudá-lo para o turno do dia.",
    },
    SubtitleCue {
        start: 27.90,
        end: 29.06,
        text: "Uma vaga acabou de ficar...",
    },
    SubtitleCue {
        start: 29.94,
        end: 30.60,
        text: "disponível.",
    },
    SubtitleCue {
        start: 31.74,
        end: 34.64,
        text: "Ainda não temos substituto para o seu turno, mas estamos cuidando disso.",
    },
    SubtitleCue {
        start: 35.36,
        end: 38.32,
        text: "Vamos tentar entrar em contato com o dono original do restaurante.",
    },
    SubtitleCue {
        start: 38.76,
        end: 40.10,
        text: "Acho que o nome do lugar era...",
    },
    SubtitleCue {
        start: 41.12,
        end: 43.64,
        text: "\"Fredbear's Family Diner\" ou algo assim.",
    },
    SubtitleCue {
        start: 44.20,
        end: 47.22,
        text: "Mas já fechou há anos, duvido que a gente consiga localizar alguém.",
    },
    SubtitleCue {
        start: 47.76,
        end: 50.82,
        text: "Então aguente só mais uma noite... Firme aí!",
    },
    SubtitleCue {
        start: 51.16,
        end: 51.72,
        text: "Boa noite!",
    },
];

const NIGHT_6_CUES: &[SubtitleCue] = &[
    SubtitleCue {
        start: 1.20,
        end: 2.15,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 3.60,
        end: 4.50,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 6.00,
        end: 6.85,
        text: "[telefone tocando]",
    },
    SubtitleCue {
        start: 8.70,
        end: 9.64,
        text: "Alô? Alô?",
    },
    SubtitleCue {
        start: 9.86,
        end: 13.62,
        text: "O que você está fazendo aí? Não recebeu o memorando?",
    },
    SubtitleCue {
        start: 14.62,
        end: 17.48,
        text: "O lugar está fechado, pelo menos por um tempo.",
    },
    SubtitleCue {
        start: 18.32,
        end: 19.75,
        text: "Alguém usou uma das fantasias.",
    },
    SubtitleCue {
        start: 20.54,
        end: 22.66,
        text: "Tínhamos uma reserva nos fundos, uma amarela...",
    },
    SubtitleCue {
        start: 23.14,
        end: 24.06,
        text: "Alguém usou.",
    },
    SubtitleCue {
        start: 25.45,
        end: 26.95,
        text: "Agora nenhum deles está agindo direito.",
    },
    SubtitleCue {
        start: 27.24,
        end: 29.10,
        text: "Escuta, apenas termine o seu turno.",
    },
    SubtitleCue {
        start: 29.15,
        end: 31.48,
        text: "É mais seguro do que tentar sair no meio da noite.",
    },
    SubtitleCue {
        start: 32.96,
        end: 35.88,
        text: "Temos mais um evento marcado para amanhã, um aniversário.",
    },
    SubtitleCue {
        start: 36.36,
        end: 37.50,
        text: "Você fica no turno do dia.",
    },
    SubtitleCue {
        start: 37.76,
        end: 38.76,
        text: "Use o seu uniforme.",
    },
    SubtitleCue {
        start: 39.40,
        end: 42.84,
        text: "Fique perto dos animatrônicos e garanta que não machuquem ninguém, certo?",
    },
    SubtitleCue {
        start: 43.86,
        end: 45.34,
        text: "Por enquanto, apenas sobreviva à noite.",
    },
    SubtitleCue {
        start: 46.60,
        end: 49.84,
        text: "Quando o lugar reabrir, eu mesmo devo assumir o turno da noite.",
    },
    SubtitleCue {
        start: 50.44,
        end: 52.00,
        text: "Certo, boa noite e boa sorte.",
    },
];

fn cues_for_night(night: u8) -> &'static [SubtitleCue] {
    match night {
        1 => NIGHT_1_CUES,
        2 => NIGHT_2_CUES,
        3 => NIGHT_3_CUES,
        4 => NIGHT_4_CUES,
        5 => NIGHT_5_CUES,
        6 => NIGHT_6_CUES,
        _ => &[],
    }
}

pub fn cue_at(night: u8, elapsed_sec: f64) -> Option<&'static str> {
    if !elapsed_sec.is_finite() || elapsed_sec < 0.0 {
        return None;
    }
    let cues = cues_for_night(night);
    let idx = cues.partition_point(|cue| cue.start <= elapsed_sec);
    if idx == 0 {
        return None;
    }
    let cue = &cues[idx - 1];
    if elapsed_sec < cue.end {
        Some(cue.text)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIGHT_DURATIONS: [(u8, f64); 6] = [
        (1, 187.971875),
        (2, 114.563875),
        (3, 85.202875),
        (4, 63.855875),
        (5, 52.191875),
        (6, 52.980000),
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
        for invalid_night in [0_u8, 7, 8, 255] {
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
    fn half_open_boundary_handles_gaps_and_adjacent_times() {
        for night in 1..=6 {
            let cues = cues_for_night(night);
            let first = cues[0];
            assert_eq!(cue_at(night, first.start), Some(first.text));
            assert_eq!(cue_at(night, first.end), None);
        }
    }
}
