let attempts = 0;

async function submitGuess() {
    const guess = document.getElementById("guessInput").value;
    const response = await fetch("/guess", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ guess: parseInt(guess) }),
    });

    const data = await response.json();
    const feedback = document.getElementById("feedback");
    const emoji = document.getElementById("emoji");
    const progressBar = document.getElementById("progressBar");

    attempts++;
    document.getElementById("attemptsText").innerText = `Attempts: ${attempts}`;

    // Update UI
    feedback.innerText = data.feedback;

    if (data.feedback.includes("Too low")) {
        emoji.innerText = "📉";
    } else if (data.feedback.includes("Too high")) {
        emoji.innerText = "📈";
    } else if (data.feedback.includes("Correct")) {
        emoji.innerText = "🎉";
        feedback.style.color = "#00ffc6";
    } else {
        emoji.innerText = "🤔";
    }

    const progress = Math.min((attempts / 10) * 100, 100);
    progressBar.style.width = `${progress}%`;
}

async function restartGame() {
    await fetch("/restart", { method: "POST" });
    document.getElementById("feedback").innerText = "Game restarted! 🚀";
    document.getElementById("emoji").innerText = "🤔";
    document.getElementById("guessInput").value = "";
    document.getElementById("attemptsText").innerText = "Attempts: 0";
    document.getElementById("progressBar").style.width = "0%";
    attempts = 0;
}
