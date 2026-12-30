package app.freezer.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import app.freezer.R

/**
 * The one screen the phone has for now: the shared folder, empty, with the way to connect it.
 * The sync engine lands behind this screen; the shape of the screen does not change with it.
 */
@Composable
fun SharedFolderScreen() {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .background(FreezerBg)
            .systemBarsPadding()
            .padding(horizontal = 20.dp),
    ) {
        Header()
        Spacer(Modifier.height(18.dp))
        EmptyFolderCard(Modifier.weight(1f))
        Spacer(Modifier.height(18.dp))
        ConnectButton()
        Spacer(Modifier.height(10.dp))
        Text(
            text = "On the same Wi-Fi it goes straight across. Otherwise it waits on your own server.",
            style = MaterialTheme.typography.bodySmall,
            color = FreezerMuted,
            textAlign = TextAlign.Center,
            modifier = Modifier.fillMaxWidth(),
        )
        Spacer(Modifier.height(18.dp))
    }
}

@Composable
private fun Header() {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(top = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(
                text = "Shared",
                style = MaterialTheme.typography.titleLarge,
                color = FreezerText,
            )
            Spacer(Modifier.height(4.dp))
            Text(
                text = "Everything you drop here shows up on your computer.",
                style = MaterialTheme.typography.bodyMedium,
                color = FreezerMuted,
            )
        }
        Spacer(Modifier.width(12.dp))
        IconButton(
            onClick = {},
            modifier = Modifier
                .size(40.dp)
                .clip(CircleShape)
                .background(FreezerSurface)
                .border(1.dp, FreezerLine, CircleShape),
        ) {
            Icon(
                imageVector = Icons.Filled.Add,
                contentDescription = "Add a device",
                tint = FreezerText,
                modifier = Modifier.size(20.dp),
            )
        }
    }
}

@Composable
private fun EmptyFolderCard(modifier: Modifier = Modifier) {
    Box(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(FreezerSurface)
            .border(1.dp, FreezerLine, RoundedCornerShape(14.dp))
            .padding(24.dp),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            Image(
                painter = painterResource(R.drawable.ic_shared_folder),
                contentDescription = null,
                modifier = Modifier.size(104.dp),
            )
            Spacer(Modifier.height(18.dp))
            Text(
                text = "Nothing here yet",
                style = MaterialTheme.typography.titleMedium,
                color = FreezerText,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = "Connect your phone and this folder appears on both, the same files in each.",
                style = MaterialTheme.typography.bodyMedium,
                color = FreezerMuted,
                textAlign = TextAlign.Center,
            )
        }
    }
}

@Composable
private fun ConnectButton() {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(52.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(FreezerSurface)
            .border(1.dp, FreezerLine, RoundedCornerShape(14.dp))
            .clickable { }
            .padding(horizontal = 18.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.Center,
    ) {
        Box(
            Modifier
                .size(8.dp)
                .clip(CircleShape)
                .background(FreezerBlueLight),
        )
        Spacer(Modifier.width(10.dp))
        Text(
            text = "Connect a device",
            style = MaterialTheme.typography.labelLarge,
            color = FreezerText,
        )
    }
}

@Preview(showBackground = true, backgroundColor = 0xFF1F2125)
@Composable
private fun SharedFolderScreenPreview() {
    FreezerTheme { SharedFolderScreen() }
}
