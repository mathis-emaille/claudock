//! Strings shown by the backend (notifications, tray menu), in the interface language.
//! The interface sends its resolved language code with the settings.

#[derive(Clone, Copy)]
pub enum Key {
    Finished,
    FinishedBody,
    Question,
    Permission,
    PlanApproval,
    PlanApprovalBody,
    WaitingAnswer,
    WaitingAnswerBody,
    ShowPanel,
    TrayShow,
    TrayWidget,
    TrayQuit,
    SampleAnswer,
    SampleQuestion,
}

/// Translated string; `{name}` is replaced by the session name where present.
pub fn tr(lang: &str, key: Key) -> &'static str {
    use Key::*;
    let i = match lang {
        "fr" => 1,
        "es" => 2,
        "de" => 3,
        "pt-BR" => 4,
        "zh-CN" => 5,
        _ => 0,
    };
    let row: [&'static str; 6] = match key {
        Finished => [
            "{name} is done",
            "{name} a terminé",
            "{name} ha terminado",
            "{name} ist fertig",
            "{name} terminou",
            "{name} 已完成",
        ],
        FinishedBody => [
            "Claude is waiting for your next instruction.",
            "Claude attend ta prochaine instruction.",
            "Claude espera tu siguiente instrucción.",
            "Claude wartet auf deine nächste Anweisung.",
            "O Claude aguarda sua próxima instrução.",
            "Claude 正在等待你的下一条指令。",
        ],
        Question => [
            "{name} has a question",
            "{name} te pose une question",
            "{name} te hace una pregunta",
            "{name} hat eine Frage",
            "{name} tem uma pergunta",
            "{name} 有个问题",
        ],
        Permission => [
            "{name} asks for permission",
            "{name} demande une autorisation",
            "{name} pide permiso",
            "{name} bittet um Erlaubnis",
            "{name} pede permissão",
            "{name} 请求授权",
        ],
        PlanApproval => [
            "{name} waits for plan approval",
            "{name} attend ta validation du plan",
            "{name} espera que apruebes el plan",
            "{name} wartet auf deine Plan-Freigabe",
            "{name} aguarda a aprovação do plano",
            "{name} 等待你批准计划",
        ],
        PlanApprovalBody => [
            "The plan is ready for your go-ahead.",
            "Le plan est prêt, il attend ton feu vert.",
            "El plan está listo, espera tu visto bueno.",
            "Der Plan ist fertig und wartet auf dein Okay.",
            "O plano está pronto, aguardando seu sinal verde.",
            "计划已就绪，等待你的确认。",
        ],
        WaitingAnswer => [
            "{name} is waiting for you",
            "{name} attend ta réponse",
            "{name} espera tu respuesta",
            "{name} wartet auf dich",
            "{name} aguarda sua resposta",
            "{name} 在等你回复",
        ],
        WaitingAnswerBody => [
            "Claude needs you to continue.",
            "Claude a besoin de toi pour continuer.",
            "Claude te necesita para continuar.",
            "Claude braucht dich, um weiterzumachen.",
            "O Claude precisa de você para continuar.",
            "Claude 需要你才能继续。",
        ],
        ShowPanel => [
            "Show the panel",
            "Afficher le panel",
            "Mostrar el panel",
            "Panel anzeigen",
            "Mostrar o painel",
            "显示面板",
        ],
        TrayShow => ["Show", "Afficher", "Mostrar", "Anzeigen", "Mostrar", "显示"],
        TrayWidget => ["Widget", "Widget", "Widget", "Widget", "Widget", "小组件"],
        TrayQuit => ["Quit", "Quitter", "Salir", "Beenden", "Sair", "退出"],
        SampleAnswer => [
            "This is what a finished task notification looks like.",
            "Voici à quoi ressemble une notification de fin de tâche.",
            "Así se ve una notificación de tarea terminada.",
            "So sieht eine Benachrichtigung über eine fertige Aufgabe aus.",
            "É assim que fica uma notificação de tarefa concluída.",
            "这就是任务完成通知的样子。",
        ],
        SampleQuestion => [
            "Keep the old API or migrate everything to v2?",
            "Tu préfères garder l'ancienne API ou tout migrer vers la v2 ?",
            "¿Mantener la API antigua o migrar todo a la v2?",
            "Alte API behalten oder alles auf v2 migrieren?",
            "Manter a API antiga ou migrar tudo para a v2?",
            "保留旧 API 还是全部迁移到 v2？",
        ],
    };
    row[i]
}

/// Like [`tr`], with the session name filled in.
pub fn tr_name(lang: &str, key: Key, name: &str) -> String {
    tr(lang, key).replace("{name}", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn falls_back_to_english_and_fills_name() {
        assert_eq!(tr_name("xx", Key::Finished, "api"), "api is done");
        assert_eq!(tr_name("fr", Key::Finished, "api"), "api a terminé");
    }
}
