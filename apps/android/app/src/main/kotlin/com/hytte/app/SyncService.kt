package com.hytte.app

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import androidx.core.content.getSystemService
import com.hytte.app.client.Failure
import kotlin.time.Duration.Companion.minutes
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch

private const val SYNC = 1
private val Pause = 15.minutes

class SyncService : JobService() {
    private var sync: Job? = null

    override fun onStartJob(parameters: JobParameters): Boolean {
        sync = app.scope.launch {
            val opened = app.opened.await()
            try {
                opened.hytte.sync()
            } catch (_: Failure) {
                jobFinished(parameters, false)
                return@launch
            }
            remind(opened)
            updateWidgets(Copy(opened.hytte))
            jobFinished(parameters, false)
        }
        return true
    }

    override fun onStopJob(parameters: JobParameters): Boolean {
        sync?.cancel()
        return false
    }
}

fun Context.keepSyncing() {
    val jobs = getSystemService<JobScheduler>() ?: return
    if (jobs.getPendingJob(SYNC) != null) return
    val service = ComponentName(this, SyncService::class.java)
    jobs.schedule(
        JobInfo.Builder(SYNC, service)
            .setPeriodic(Pause.inWholeMilliseconds)
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setPersisted(true)
            .build(),
    )
}
