/*
 * LunarTune (2026)
 * © cognitiveshadows03 — github.com/cognitiveshadows03
 * GPL-3.0 License | Contributors: see git history
 * Do not remove or alter this notice. - Per GPL-3.0 Section 4 & Section 5
 */

package dev.citali.lunartune.desktop.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.citali.lunartune.desktop.app.DesktopAppViewModel

/** The setup wizard's steps, compact: welcome, look, integrations, ready. */
private enum class SetupStep(val label: String) {
    WELCOME("Welcome"),
    LOOK("Your look"),
    INTEGRATIONS("Integrations"),
    READY("Ready"),
}

/**
 * The compact setup wizard, after the reference layout: a tinted hero pane on
 * the left with the brand, the step count and progress, and the step content on
 * the right with Back / Continue. Every choice is persisted as it is made.
 */
@Composable
fun Onboarding(viewModel: DesktopAppViewModel, modifier: Modifier = Modifier) {
    val steps = SetupStep.entries
    var index by rememberSaveable { mutableIntStateOf(0) }
    val step = steps[index]

    Row(modifier = modifier.fillMaxSize().padding(14.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
        SetupHero(step, index, steps.size, Modifier.weight(0.8f).fillMaxHeight())
        Surface(
            shape = RoundedCornerShape(28.dp),
            color = MaterialTheme.colorScheme.surface,
            modifier = Modifier.weight(1.2f).fillMaxHeight(),
        ) {
            Column(Modifier.fillMaxSize().padding(horizontal = 28.dp, vertical = 24.dp)) {
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                    when (step) {
                        SetupStep.WELCOME -> WelcomeStep()
                        SetupStep.LOOK -> LookStep(viewModel)
                        SetupStep.INTEGRATIONS -> IntegrationsStep(viewModel)
                        SetupStep.READY -> ReadyStep(viewModel)
                    }
                }

                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth()) {
                    if (index > 0) {
                        Surface(
                            shape = CircleShape,
                            color = MaterialTheme.colorScheme.secondaryContainer,
                            modifier = Modifier.size(40.dp).clickable { index -= 1 },
                        ) {
                            Box(contentAlignment = Alignment.Center) {
                                Icon(
                                    ArrowBackIcon,
                                    contentDescription = "Back",
                                    tint = MaterialTheme.colorScheme.onSecondaryContainer,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }
                    Spacer(Modifier.weight(1f))
                    Surface(
                        shape = RoundedCornerShape(50),
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.clickable {
                            if (index == steps.size - 1) {
                                viewModel.completeOnboarding()
                            } else {
                                index += 1
                            }
                        },
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            modifier = Modifier.padding(horizontal = 22.dp, vertical = 10.dp),
                        ) {
                            Text(
                                if (index == steps.size - 1) "Finish" else "Continue",
                                style = MaterialTheme.typography.labelLarge,
                                color = MaterialTheme.colorScheme.onPrimary,
                            )
                            Icon(
                                ArrowForwardIcon,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onPrimary,
                                modifier = Modifier.size(15.dp),
                            )
                        }
                    }
                }
            }
        }
    }
}

/** The tinted left pane: brand, soft mark, step count and progress. */
@Composable
private fun SetupHero(
    step: SetupStep,
    index: Int,
    count: Int,
    modifier: Modifier = Modifier,
) {
    Surface(shape = RoundedCornerShape(28.dp), color = MaterialTheme.colorScheme.primaryContainer, modifier = modifier) {
        Column(Modifier.fillMaxSize().padding(24.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Box(
                    Modifier.size(32.dp).clip(RoundedCornerShape(10.dp)).background(MaterialTheme.colorScheme.secondaryContainer),
                    contentAlignment = Alignment.Center,
                ) { Text("☾", color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleMedium) }
                Text(
                    "LunarTune",
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.Bold,
                    color = MaterialTheme.colorScheme.onPrimaryContainer,
                )
            }

            Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                Box(
                    Modifier.size(150.dp).clip(CircleShape).background(MaterialTheme.colorScheme.secondaryContainer),
                    contentAlignment = Alignment.Center,
                ) {
                    Box(
                        Modifier.size(112.dp).clip(CircleShape).background(MaterialTheme.colorScheme.primaryContainer),
                        contentAlignment = Alignment.Center,
                    ) {
                        val mark: ImageVector =
                            when (step) {
                                SetupStep.WELCOME -> DarkModeIcon
                                SetupStep.LOOK -> LightModeIcon
                                SetupStep.INTEGRATIONS -> DiscordIcon
                                SetupStep.READY -> CheckIcon
                            }
                        Icon(
                            mark,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.size(44.dp),
                        )
                    }
                }
            }

            Text(
                "${index + 1} / $count",
                style = MaterialTheme.typography.displaySmall,
                fontWeight = FontWeight.Bold,
                color = MaterialTheme.colorScheme.onPrimaryContainer,
            )
            Text(
                step.label,
                style = MaterialTheme.typography.titleMedium,
                color = MaterialTheme.colorScheme.onPrimaryContainer,
            )
            Spacer(Modifier.height(10.dp))
            LinearProgressIndicator(
                progress = { (index + 1f) / count },
                color = MaterialTheme.colorScheme.primary,
                trackColor = MaterialTheme.colorScheme.secondaryContainer,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}

@Composable
private fun StepChip(text: String) {
    Surface(shape = RoundedCornerShape(50), color = MaterialTheme.colorScheme.secondaryContainer) {
        Text(
            text,
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSecondaryContainer,
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
        )
    }
}

@Composable
private fun WelcomeStep() {
    StepChip("Welcome")
    Text(
        "A little setup.\nA lot of music.",
        style = MaterialTheme.typography.headlineLarge,
        fontWeight = FontWeight.Bold,
    )
    Text(
        "Search YouTube Music, follow along with word-synced lyrics, and tune the integrations you actually use.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    Surface(shape = RoundedCornerShape(16.dp), color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f)) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(16.dp)) {
            Icon(InfoIcon, contentDescription = null, tint = MaterialTheme.colorScheme.primary, modifier = Modifier.size(20.dp))
            Spacer(Modifier.width(12.dp))
            Text(
                "A setup that stays done. Your look and integrations are remembered between launches.",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun LookStep(viewModel: DesktopAppViewModel) {
    StepChip("Your look")
    Text("Set the mood.", style = MaterialTheme.typography.headlineLarge, fontWeight = FontWeight.Bold)
    Text(
        "Choose an appearance mode, a palette, or sync with your Windows accent colour.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
    AppearanceControls(viewModel)
}

@Composable
private fun IntegrationsStep(viewModel: DesktopAppViewModel) {
    val integrations by viewModel.integrations.collectAsState()

    StepChip("Integrations")
    Text("Good music travels.", style = MaterialTheme.typography.headlineLarge, fontWeight = FontWeight.Bold)
    Text(
        "Share what you are listening to, or skip this entirely — you can change it in Settings.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )

    IntegrationCard(
        icon = { Icon(DiscordIcon, contentDescription = null, modifier = Modifier.size(22.dp)) },
        title = "Discord Rich Presence",
        description = "Show the current track as your Discord activity.",
        checked = integrations.discordEnabled,
        onCheckedChange = { value -> viewModel.updateIntegrations { it.copy(discordEnabled = value) } },
    ) {
        OutlinedTextField(
            value = integrations.discordApplicationId,
            onValueChange = { value -> viewModel.updateIntegrations { it.copy(discordApplicationId = value) } },
            label = { Text("Discord application ID") },
            singleLine = true,
            shape = RoundedCornerShape(12.dp),
            modifier = Modifier.fillMaxWidth(),
        )
    }

    IntegrationCard(
        icon = { Icon(LastFmIcon, contentDescription = null, modifier = Modifier.size(22.dp)) },
        title = "Last.fm",
        description = "Scrobble the tracks you listen to.",
        checked = integrations.lastfmEnabled,
        onCheckedChange = { value -> viewModel.updateIntegrations { it.copy(lastfmEnabled = value) } },
    ) {
        OutlinedTextField(
            value = integrations.lastfmSessionKey,
            onValueChange = { value -> viewModel.updateIntegrations { it.copy(lastfmSessionKey = value) } },
            label = { Text("Session key") },
            singleLine = true,
            shape = RoundedCornerShape(12.dp),
            modifier = Modifier.fillMaxWidth(),
        )
    }
}

@Composable
private fun ReadyStep(viewModel: DesktopAppViewModel) {
    val appearance by viewModel.appearance.collectAsState()

    StepChip("Ready")
    Text("All set.", style = MaterialTheme.typography.headlineLarge, fontWeight = FontWeight.Bold)
    Text(
        "The look is saved, the integrations are wired. Enjoy the music.",
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )

    Surface(shape = RoundedCornerShape(16.dp), color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.35f)) {
        Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Text(
                "Appearance: ${appearance.mode.name.lowercase().replaceFirstChar { it.uppercase() }}" +
                    (appearance.paletteId?.let { id -> " · ${PalettePresets.firstOrNull { it.id == id }?.label ?: id}" } ?: ""),
                style = MaterialTheme.typography.bodyMedium,
            )
            Text(
                "Tip: Space toggles playback, and the picture-in-picture button opens a floating mini player.",
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}
