package com.shuying.wallpaperrs; // 声明包名

import android.graphics.SurfaceTexture; // 引入依赖 android.graphics.SurfaceTexture
import android.media.MediaMetadataRetriever; // 引入依赖 android.media.MediaMetadataRetriever
import android.media.MediaPlayer; // 引入依赖 android.media.MediaPlayer
import android.opengl.EGL14; // 引入依赖 android.opengl.EGL14
import android.opengl.EGLConfig; // 引入依赖 android.opengl.EGLConfig
import android.opengl.EGLContext; // 引入依赖 android.opengl.EGLContext
import android.opengl.EGLDisplay; // 引入依赖 android.opengl.EGLDisplay
import android.opengl.EGLSurface; // 引入依赖 android.opengl.EGLSurface
import android.opengl.GLES11Ext; // 引入依赖 android.opengl.GLES11Ext
import android.opengl.GLES20; // 引入依赖 android.opengl.GLES20
import android.opengl.Matrix; // 引入依赖 android.opengl.Matrix
import android.os.Handler; // 引入依赖 android.os.Handler
import android.os.Looper; // 引入依赖 android.os.Looper
import android.service.wallpaper.WallpaperService; // 引入依赖 android.service.wallpaper.WallpaperSe...
import android.util.Log; // 引入依赖 android.util.Log
import android.view.Choreographer; // 引入依赖 android.view.Choreographer
import android.view.Surface; // 引入依赖 android.view.Surface
import android.view.SurfaceHolder; // 引入依赖 android.view.SurfaceHolder

import java.io.File; // 引入依赖 java.io.File
import java.nio.ByteBuffer; // 引入依赖 java.nio.ByteBuffer
import java.nio.ByteOrder; // 引入依赖 java.nio.ByteOrder
import java.nio.FloatBuffer; // 引入依赖 java.nio.FloatBuffer

/**
 * Plays the user-selected video as a looping, muted live wallpaper.
 *
 * MediaPlayer alone stretches a video to the wallpaper surface or crops it.
 * The video is decoded into a SurfaceTexture here and drawn by OpenGL with an
 * aspect-fit viewport, so the complete frame stays visible on every screen
 * shape.
 */
public final class VideoWallpaperService extends WallpaperService { // 定义类 VideoWallpaperService
    private static final String TAG = "WallpaperStudio"; // 赋值 private static final ...
    private static final String VIDEO_RELATIVE_PATH = "live-wallpaper/current-video"; // 赋值 private static final ...
    private static final long FILE_POLL_MS = 1_500L; // 赋值 private static final ...

    @Override // 注解/属性标记
    public Engine onCreateEngine() { // 定义方法 onCreateEngine
        return new VideoEngine(); // 返回结果
    } // 结束代码块

    private final class VideoEngine extends Engine { // 定义类 VideoEngine
        private final Handler handler = new Handler(Looper.getMainLooper()); // 赋值 private final Handler...
        private final Runnable filePoll = new Runnable() { // 赋值 private final Runnabl...
            @Override // 注解/属性标记
            public void run() { // 定义方法 run
                if (isVisible()) { // 条件判断
                    ensurePlaying(); // 调用 ensurePlaying
                    handler.postDelayed(this, FILE_POLL_MS); // 执行语句
                } // 结束代码块
            } // 结束代码块
        }; // 结束代码块
        private VideoRenderer renderer; // 执行语句
        private File loadedVideo; // 执行语句
        private long loadedModified; // 执行语句

        @Override // 注解/属性标记
        public void onVisibilityChanged(boolean visible) { // 定义方法 onVisibilityChanged
            if (visible) { // 条件判断
                ensurePlaying(); // 调用 ensurePlaying
                if (renderer != null) { // 条件判断
                    renderer.setVisible(true); // 执行语句
                } // 结束代码块
                handler.removeCallbacks(filePoll); // 执行语句
                handler.postDelayed(filePoll, FILE_POLL_MS); // 执行语句
            } else { // 否则分支
                handler.removeCallbacks(filePoll); // 执行语句
                if (renderer != null) { // 条件判断
                    renderer.setVisible(false); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        @Override // 注解/属性标记
        public void onSurfaceCreated(SurfaceHolder holder) { // 定义方法 onSurfaceCreated
            Log.i(TAG, "live wallpaper surface created"); // 执行语句
            ensurePlaying(); // 调用 ensurePlaying
        } // 结束代码块

        @Override // 注解/属性标记
        public void onSurfaceChanged(SurfaceHolder holder, int format, int width, int height) { // 定义方法 onSurfaceChanged
            Log.i(TAG, "live wallpaper surface changed: " + width + "x" + height); // 执行语句
            if (renderer != null) { // 条件判断
                renderer.setOutput(holder.getSurface(), width, height); // 执行语句
            } // 结束代码块
            ensurePlaying(); // 调用 ensurePlaying
        } // 结束代码块

        @Override // 注解/属性标记
        public void onSurfaceDestroyed(SurfaceHolder holder) { // 定义方法 onSurfaceDestroyed
            Log.i(TAG, "live wallpaper surface destroyed"); // 执行语句
            releaseRenderer(); // 调用 releaseRenderer
        } // 结束代码块

        @Override // 注解/属性标记
        public void onDestroy() { // 定义方法 onDestroy
            handler.removeCallbacksAndMessages(null); // 执行语句
            releaseRenderer(); // 调用 releaseRenderer
        } // 结束代码块

        private void ensurePlaying() { // 定义方法 ensurePlaying
            if (!isVisible()) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            Surface surface = getSurfaceHolder().getSurface(); // 赋值 Surface surface
            File video = new File(getFilesDir(), VIDEO_RELATIVE_PATH); // 赋值 File video
            if (surface == null || !surface.isValid() || !video.isFile()) { // 条件判断
                if (video.isFile()) { // 条件判断
                    Log.w(TAG, "live wallpaper waiting for a valid surface"); // 执行语句
                } else { // 否则分支
                    Log.w(TAG, "live wallpaper video is missing: " + video); // 执行语句
                } // 结束代码块
                return; // 返回结果
            } // 结束代码块

            long modified = video.lastModified(); // 赋值 long modified
            if (renderer != null // 条件判断
                    && (loadedVideo == null // 执行语句
                    || !loadedVideo.equals(video) // 执行语句
                    || modified != loadedModified)) { // 执行语句
                Log.i(TAG, "live wallpaper video changed, reloading"); // 执行语句
                releaseRenderer(); // 调用 releaseRenderer
            } // 结束代码块
            if (renderer == null) { // 条件判断
                android.graphics.Rect frame = getSurfaceHolder().getSurfaceFrame(); // 赋值 android.graphics.Rect...
                int width = frame.width() > 0 ? frame.width() : 1; // 赋值 int width
                int height = frame.height() > 0 ? frame.height() : 1; // 赋值 int height
                Log.i(TAG, "preparing live wallpaper video: " + video.length() + " bytes"); // 执行语句
                renderer = new VideoRenderer(video, surface, width, height); // 赋值 renderer
                loadedVideo = video; // 赋值 loadedVideo
                loadedModified = modified; // 赋值 loadedModified
                if (!renderer.isReady()) { // 条件判断
                    releaseRenderer(); // 调用 releaseRenderer
                    return; // 返回结果
                } // 结束代码块
            } // 结束代码块
            renderer.ensurePlaying(); // 执行语句
        } // 结束代码块

        private void releaseRenderer() { // 定义方法 releaseRenderer
            loadedModified = 0; // 赋值 loadedModified
            if (renderer != null) { // 条件判断
                renderer.release(); // 执行语句
                renderer = null; // 赋值 renderer
            } // 结束代码块
        } // 结束代码块
    } // 结束代码块

    private static final class VideoRenderer implements SurfaceTexture.OnFrameAvailableListener { // 定义类 VideoRenderer
        private static final String VERTEX_SHADER = // 执行语句
                "attribute vec4 aPosition;\n" // 执行语句
                        + "attribute vec4 aTexCoord;\n" // 执行语句
                        + "uniform mat4 uTexMatrix;\n" // 执行语句
                        + "varying vec2 vTexCoord;\n" // 执行语句
                        + "void main() {\n" // 执行语句
                        + "  gl_Position = aPosition;\n" // 赋值 + "  gl_Position
                        + "  vTexCoord = (uTexMatrix * aTexCoord).xy;\n" // 赋值 + "  vTexCoord
                        + "}\n"; // 执行语句
        private static final String FRAGMENT_SHADER = // 执行语句
                "#extension GL_OES_EGL_image_external : require\n" // 定义扩展 GL_OES_EGL_image_external
                        + "precision mediump float;\n" // 执行语句
                        + "uniform samplerExternalOES uTexture;\n" // 执行语句
                        + "varying vec2 vTexCoord;\n" // 执行语句
                        + "void main() {\n" // 执行语句
                        + "  gl_FragColor = texture2D(uTexture, vTexCoord);\n" // 赋值 + "  gl_FragColor
                        + "}\n"; // 执行语句
        private static final float[] POSITIONS = { // 赋值 private static final ...
                -1f, -1f, // 执行语句
                1f, -1f, // 执行语句
                -1f, 1f, // 执行语句
                1f, 1f, // 执行语句
        }; // 结束代码块
        private static final float[] TEX_COORDS = { // 赋值 private static final ...
                0f, 0f, // 执行语句
                1f, 0f, // 执行语句
                0f, 1f, // 执行语句
                1f, 1f, // 执行语句
        }; // 结束代码块

        private final File videoFile; // 执行语句
        private final Handler handler = new Handler(Looper.getMainLooper()); // 赋值 private final Handler...
        private final Choreographer choreographer = Choreographer.getInstance(); // 赋值 private final Choreog...
        private final float[] surfaceTextureMatrix = new float[16]; // 赋值 private final float[]...
        private final float[] rotationMatrix = new float[16]; // 赋值 private final float[]...
        private final float[] textureMatrix = new float[16]; // 赋值 private final float[]...
        private final Choreographer.FrameCallback frameCallback = // 执行语句
                new Choreographer.FrameCallback() { // 执行语句
                    @Override // 注解/属性标记
                    public void doFrame(long frameTimeNanos) { // 定义方法 doFrame
                        framePosted = false; // 赋值 framePosted
                        if (frameAvailable && visible && !released) { // 条件判断
                            drawFrame(); // 调用 drawFrame
                        } // 结束代码块
                    } // 结束代码块
                }; // 结束代码块

        private Surface outputSurface; // 执行语句
        private int outputWidth; // 执行语句
        private int outputHeight; // 执行语句
        private EGLDisplay eglDisplay = EGL14.EGL_NO_DISPLAY; // 赋值 private EGLDisplay eg...
        private EGLContext eglContext = EGL14.EGL_NO_CONTEXT; // 赋值 private EGLContext eg...
        private EGLSurface eglSurface = EGL14.EGL_NO_SURFACE; // 赋值 private EGLSurface eg...
        private EGLConfig eglConfig; // 执行语句
        private SurfaceTexture surfaceTexture; // 执行语句
        private Surface videoSurface; // 执行语句
        private MediaPlayer player; // 执行语句
        private FloatBuffer positionBuffer; // 执行语句
        private FloatBuffer texCoordBuffer; // 执行语句
        private int textureId; // 执行语句
        private int program; // 执行语句
        private int positionHandle; // 执行语句
        private int texCoordHandle; // 执行语句
        private int textureMatrixHandle; // 执行语句
        private int textureHandle; // 执行语句
        private int videoWidth; // 执行语句
        private int videoHeight; // 执行语句
        private int videoRotation; // 执行语句
        private boolean prepared; // 执行语句
        private boolean glReady; // 执行语句
        private boolean frameAvailable; // 执行语句
        private boolean framePosted; // 执行语句
        private boolean visible = true; // 赋值 private boolean visible
        private boolean released; // 执行语句

        VideoRenderer(File videoFile, Surface surface, int width, int height) { // 调用 VideoRenderer
            this.videoFile = videoFile; // 赋值 this.videoFile
            setOutput(surface, width, height); // 调用 setOutput
            readVideoMetadata(); // 调用 readVideoMetadata
            if (!initGl()) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            glReady = true; // 赋值 glReady
            ensurePlaying(); // 调用 ensurePlaying
        } // 结束代码块

        boolean isReady() { // 执行语句
            return glReady && !released; // 返回结果
        } // 结束代码块

        void setOutput(Surface surface, int width, int height) { // 执行语句
            outputSurface = surface; // 赋值 outputSurface
            outputWidth = Math.max(1, width); // 赋值 outputWidth
            outputHeight = Math.max(1, height); // 赋值 outputHeight
            if (glReady && !released) { // 条件判断
                releaseEglSurface(); // 调用 releaseEglSurface
                createEglSurface(); // 调用 createEglSurface
            } // 结束代码块
        } // 结束代码块

        void setVisible(boolean nextVisible) { // 执行语句
            visible = nextVisible; // 赋值 visible
            if (released) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            if (visible) { // 条件判断
                ensurePlaying(); // 调用 ensurePlaying
            } else { // 否则分支
                choreographer.removeFrameCallback(frameCallback); // 执行语句
                framePosted = false; // 赋值 framePosted
                if (player != null && player.isPlaying()) { // 条件判断
                    player.pause(); // 执行语句
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        void ensurePlaying() { // 执行语句
            if (released || !glReady || !visible) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            if (player == null) { // 条件判断
                createPlayer(); // 调用 createPlayer
                return; // 返回结果
            } // 结束代码块
            if (prepared && !player.isPlaying()) { // 条件判断
                player.start(); // 执行语句
                scheduleFrame(); // 调用 scheduleFrame
            } // 结束代码块
        } // 结束代码块

        private void createPlayer() { // 定义方法 createPlayer
            if (surfaceTexture == null) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            try { // 异常捕获块
                player = new MediaPlayer(); // 赋值 player
                player.setDataSource(videoFile.getAbsolutePath()); // 执行语句
                if (videoWidth > 0 && videoHeight > 0) { // 条件判断
                    surfaceTexture.setDefaultBufferSize(videoWidth, videoHeight); // 执行语句
                } // 结束代码块
                player.setSurface(videoSurface); // 执行语句
                player.setLooping(true); // 执行语句
                player.setVolume(0f, 0f); // 执行语句
                player.setOnPreparedListener(mediaPlayer -> { // 执行语句
                    if (released || player != mediaPlayer) { // 条件判断
                        return; // 返回结果
                    } // 结束代码块
                    if (videoWidth <= 0 || videoHeight <= 0) { // 条件判断
                        videoWidth = mediaPlayer.getVideoWidth(); // 赋值 videoWidth
                        videoHeight = mediaPlayer.getVideoHeight(); // 赋值 videoHeight
                        if (videoWidth > 0 && videoHeight > 0) { // 条件判断
                            surfaceTexture.setDefaultBufferSize(videoWidth, videoHeight); // 执行语句
                        } // 结束代码块
                    } // 结束代码块
                    prepared = true; // 赋值 prepared
                    Log.i(TAG, "live wallpaper video prepared: " // 执行语句
                            + videoWidth + "x" + videoHeight // 执行语句
                            + " rotation=" + videoRotation); // 执行语句
                    if (visible) { // 条件判断
                        mediaPlayer.start(); // 执行语句
                        scheduleFrame(); // 调用 scheduleFrame
                    } // 结束代码块
                }); // 结束代码块
                player.setOnErrorListener((mediaPlayer, what, extra) -> { // 执行语句
                    Log.e(TAG, "live wallpaper MediaPlayer error: " + what + "/" + extra); // 执行语句
                    releasePlayer(); // 调用 releasePlayer
                    return true; // 返回结果
                }); // 结束代码块
                player.prepareAsync(); // 执行语句
            } catch (Exception error) { // 捕获并处理异常
                Log.e(TAG, "live wallpaper failed to play", error); // 执行语句
                releasePlayer(); // 调用 releasePlayer
            } // 结束代码块
        } // 结束代码块

        private void readVideoMetadata() { // 定义方法 readVideoMetadata
            MediaMetadataRetriever retriever = new MediaMetadataRetriever(); // 赋值 MediaMetadataRetrieve...
            try { // 异常捕获块
                retriever.setDataSource(videoFile.getAbsolutePath()); // 执行语句
                videoWidth = parseMetadataInt(retriever, // 赋值 videoWidth
                        MediaMetadataRetriever.METADATA_KEY_VIDEO_WIDTH); // 执行语句
                videoHeight = parseMetadataInt(retriever, // 赋值 videoHeight
                        MediaMetadataRetriever.METADATA_KEY_VIDEO_HEIGHT); // 执行语句
                videoRotation = parseMetadataInt(retriever, // 赋值 videoRotation
                        MediaMetadataRetriever.METADATA_KEY_VIDEO_ROTATION); // 执行语句
            } catch (Exception error) { // 捕获并处理异常
                Log.w(TAG, "live wallpaper could not read video metadata", error); // 执行语句
            } finally { // 最终清理逻辑
                try { // 异常捕获块
                    retriever.release(); // 执行语句
                } catch (Exception ignored) { // 捕获并处理异常
                } // 结束代码块
            } // 结束代码块
        } // 结束代码块

        private int parseMetadataInt(MediaMetadataRetriever retriever, int key) { // 定义方法 parseMetadataInt
            String value = retriever.extractMetadata(key); // 赋值 String value
            if (value == null || value.isEmpty()) { // 条件判断
                return 0; // 返回结果
            } // 结束代码块
            try { // 异常捕获块
                return Integer.parseInt(value); // 返回结果
            } catch (NumberFormatException ignored) { // 捕获并处理异常
                return 0; // 返回结果
            } // 结束代码块
        } // 结束代码块

        private boolean initGl() { // 定义方法 initGl
            eglDisplay = EGL14.eglGetDisplay(EGL14.EGL_DEFAULT_DISPLAY); // 赋值 eglDisplay
            if (eglDisplay == EGL14.EGL_NO_DISPLAY) { // 条件判断
                Log.e(TAG, "live wallpaper EGL display unavailable"); // 执行语句
                return false; // 返回结果
            } // 结束代码块
            int[] version = new int[2]; // 赋值 int[] version
            if (!EGL14.eglInitialize(eglDisplay, version, 0, version, 1)) { // 条件判断
                Log.e(TAG, "live wallpaper eglInitialize failed"); // 执行语句
                return false; // 返回结果
            } // 结束代码块
            int[] configAttributes = { // 赋值 int[] configAttributes
                    EGL14.EGL_RED_SIZE, 8, // 执行语句
                    EGL14.EGL_GREEN_SIZE, 8, // 执行语句
                    EGL14.EGL_BLUE_SIZE, 8, // 执行语句
                    EGL14.EGL_ALPHA_SIZE, 8, // 执行语句
                    EGL14.EGL_SURFACE_TYPE, EGL14.EGL_WINDOW_BIT, // 执行语句
                    EGL14.EGL_RENDERABLE_TYPE, EGL14.EGL_OPENGL_ES2_BIT, // 执行语句
                    EGL14.EGL_NONE, // 执行语句
            }; // 结束代码块
            EGLConfig[] configs = new EGLConfig[1]; // 赋值 EGLConfig[] configs
            int[] configCount = new int[1]; // 赋值 int[] configCount
            if (!EGL14.eglChooseConfig(eglDisplay, configAttributes, 0, // 条件判断
                    configs, 0, configs.length, configCount, 0) // 执行语句
                    || configCount[0] <= 0) { // 执行语句
                Log.e(TAG, "live wallpaper EGL config unavailable"); // 执行语句
                return false; // 返回结果
            } // 结束代码块
            eglConfig = configs[0]; // 赋值 eglConfig
            int[] contextAttributes = { // 赋值 int[] contextAttributes
                    EGL14.EGL_CONTEXT_CLIENT_VERSION, 2, // 执行语句
                    EGL14.EGL_NONE, // 执行语句
            }; // 结束代码块
            eglContext = EGL14.eglCreateContext(eglDisplay, eglConfig, // 赋值 eglContext
                    EGL14.EGL_NO_CONTEXT, contextAttributes, 0); // 执行语句
            if (eglContext == EGL14.EGL_NO_CONTEXT) { // 条件判断
                Log.e(TAG, "live wallpaper EGL context unavailable"); // 执行语句
                return false; // 返回结果
            } // 结束代码块
            if (!createEglSurface()) { // 条件判断
                return false; // 返回结果
            } // 结束代码块
            return initProgram(); // 返回结果
        } // 结束代码块

        private boolean createEglSurface() { // 定义方法 createEglSurface
            if (eglDisplay == EGL14.EGL_NO_DISPLAY // 条件判断
                    || eglConfig == null // 执行语句
                    || outputSurface == null // 执行语句
                    || !outputSurface.isValid()) { // 执行语句
                return false; // 返回结果
            } // 结束代码块
            int[] attributes = {EGL14.EGL_NONE}; // 赋值 int[] attributes
            eglSurface = EGL14.eglCreateWindowSurface(eglDisplay, eglConfig, // 赋值 eglSurface
                    outputSurface, attributes, 0); // 执行语句
            if (eglSurface == EGL14.EGL_NO_SURFACE) { // 条件判断
                Log.e(TAG, "live wallpaper EGL window surface unavailable"); // 执行语句
                return false; // 返回结果
            } // 结束代码块
            if (!EGL14.eglMakeCurrent(eglDisplay, eglSurface, eglSurface, eglContext)) { // 条件判断
                Log.e(TAG, "live wallpaper eglMakeCurrent failed"); // 执行语句
                return false; // 返回结果
            } // 结束代码块
            return true; // 返回结果
        } // 结束代码块

        private boolean initProgram() { // 定义方法 initProgram
            int vertexShader = compileShader(GLES20.GL_VERTEX_SHADER, VERTEX_SHADER); // 赋值 int vertexShader
            int fragmentShader = compileShader(GLES20.GL_FRAGMENT_SHADER, FRAGMENT_SHADER); // 赋值 int fragmentShader
            if (vertexShader == 0 || fragmentShader == 0) { // 条件判断
                return false; // 返回结果
            } // 结束代码块
            program = GLES20.glCreateProgram(); // 赋值 program
            GLES20.glAttachShader(program, vertexShader); // 执行语句
            GLES20.glAttachShader(program, fragmentShader); // 执行语句
            GLES20.glLinkProgram(program); // 执行语句
            int[] linkStatus = new int[1]; // 赋值 int[] linkStatus
            GLES20.glGetProgramiv(program, GLES20.GL_LINK_STATUS, linkStatus, 0); // 执行语句
            GLES20.glDeleteShader(vertexShader); // 执行语句
            GLES20.glDeleteShader(fragmentShader); // 执行语句
            if (linkStatus[0] != GLES20.GL_TRUE) { // 条件判断
                Log.e(TAG, "live wallpaper shader link failed: " // 执行语句
                        + GLES20.glGetProgramInfoLog(program)); // 执行语句
                return false; // 返回结果
            } // 结束代码块
            positionHandle = GLES20.glGetAttribLocation(program, "aPosition"); // 赋值 positionHandle
            texCoordHandle = GLES20.glGetAttribLocation(program, "aTexCoord"); // 赋值 texCoordHandle
            textureMatrixHandle = GLES20.glGetUniformLocation(program, "uTexMatrix"); // 赋值 textureMatrixHandle
            textureHandle = GLES20.glGetUniformLocation(program, "uTexture"); // 赋值 textureHandle
            positionBuffer = floatBuffer(POSITIONS); // 赋值 positionBuffer
            texCoordBuffer = floatBuffer(TEX_COORDS); // 赋值 texCoordBuffer

            int[] textures = new int[1]; // 赋值 int[] textures
            GLES20.glGenTextures(1, textures, 0); // 执行语句
            textureId = textures[0]; // 赋值 textureId
            GLES20.glBindTexture(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, textureId); // 执行语句
            GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, // 执行语句
                    GLES20.GL_TEXTURE_MIN_FILTER, GLES20.GL_LINEAR); // 执行语句
            GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, // 执行语句
                    GLES20.GL_TEXTURE_MAG_FILTER, GLES20.GL_LINEAR); // 执行语句
            GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, // 执行语句
                    GLES20.GL_TEXTURE_WRAP_S, GLES20.GL_CLAMP_TO_EDGE); // 执行语句
            GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, // 执行语句
                    GLES20.GL_TEXTURE_WRAP_T, GLES20.GL_CLAMP_TO_EDGE); // 执行语句
            surfaceTexture = new SurfaceTexture(textureId); // 赋值 surfaceTexture
            surfaceTexture.setOnFrameAvailableListener(this, handler); // 执行语句
            if (videoWidth > 0 && videoHeight > 0) { // 条件判断
                surfaceTexture.setDefaultBufferSize(videoWidth, videoHeight); // 执行语句
            } // 结束代码块
            videoSurface = new Surface(surfaceTexture); // 赋值 videoSurface
            return true; // 返回结果
        } // 结束代码块

        private int compileShader(int type, String source) { // 定义方法 compileShader
            int shader = GLES20.glCreateShader(type); // 赋值 int shader
            GLES20.glShaderSource(shader, source); // 执行语句
            GLES20.glCompileShader(shader); // 执行语句
            int[] compiled = new int[1]; // 赋值 int[] compiled
            GLES20.glGetShaderiv(shader, GLES20.GL_COMPILE_STATUS, compiled, 0); // 执行语句
            if (compiled[0] != GLES20.GL_TRUE) { // 条件判断
                Log.e(TAG, "live wallpaper shader compile failed: " // 执行语句
                        + GLES20.glGetShaderInfoLog(shader)); // 执行语句
                GLES20.glDeleteShader(shader); // 执行语句
                return 0; // 返回结果
            } // 结束代码块
            return shader; // 返回结果
        } // 结束代码块

        private FloatBuffer floatBuffer(float[] values) { // 定义方法 floatBuffer
            FloatBuffer buffer = ByteBuffer // 赋值 FloatBuffer buffer
                    .allocateDirect(values.length * Float.BYTES) // 执行语句
                    .order(ByteOrder.nativeOrder()) // 执行语句
                    .asFloatBuffer(); // 执行语句
            buffer.put(values).position(0); // 执行语句
            return buffer; // 返回结果
        } // 结束代码块

        @Override // 注解/属性标记
        public void onFrameAvailable(SurfaceTexture surfaceTexture) { // 定义方法 onFrameAvailable
            frameAvailable = true; // 赋值 frameAvailable
            scheduleFrame(); // 调用 scheduleFrame
        } // 结束代码块

        private void scheduleFrame() { // 定义方法 scheduleFrame
            if (framePosted || !visible || released || !glReady) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            framePosted = true; // 赋值 framePosted
            choreographer.postFrameCallback(frameCallback); // 执行语句
        } // 结束代码块

        private void drawFrame() { // 定义方法 drawFrame
            if (surfaceTexture == null || player == null) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            if (eglDisplay == EGL14.EGL_NO_DISPLAY // 条件判断
                    || eglSurface == EGL14.EGL_NO_SURFACE) { // 执行语句
                return; // 返回结果
            } // 结束代码块
            if (!EGL14.eglMakeCurrent(eglDisplay, eglSurface, eglSurface, eglContext)) { // 条件判断
                Log.w(TAG, "live wallpaper lost its EGL context"); // 执行语句
                return; // 返回结果
            } // 结束代码块
            try { // 异常捕获块
                surfaceTexture.updateTexImage(); // 执行语句
                surfaceTexture.getTransformMatrix(surfaceTextureMatrix); // 执行语句
            } catch (Exception error) { // 捕获并处理异常
                Log.w(TAG, "live wallpaper frame unavailable", error); // 执行语句
                frameAvailable = false; // 赋值 frameAvailable
                return; // 返回结果
            } // 结束代码块
            frameAvailable = false; // 赋值 frameAvailable

            int displayWidth = videoWidth; // 赋值 int displayWidth
            int displayHeight = videoHeight; // 赋值 int displayHeight
            if (displayWidth <= 0 || displayHeight <= 0) { // 条件判断
                displayWidth = player.getVideoWidth(); // 赋值 displayWidth
                displayHeight = player.getVideoHeight(); // 赋值 displayHeight
            } // 结束代码块
            if (displayWidth <= 0 || displayHeight <= 0) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            if (videoRotation == 90 || videoRotation == 270) { // 条件判断
                int swap = displayWidth; // 赋值 int swap
                displayWidth = displayHeight; // 赋值 displayWidth
                displayHeight = swap; // 赋值 displayHeight
            } // 结束代码块

            float scale = Math.min( // 赋值 float scale
                    outputWidth / (float) displayWidth, // 执行语句
                    outputHeight / (float) displayHeight); // 执行语句
            int drawWidth = Math.max(1, Math.round(displayWidth * scale)); // 赋值 int drawWidth
            int drawHeight = Math.max(1, Math.round(displayHeight * scale)); // 赋值 int drawHeight
            int left = (outputWidth - drawWidth) / 2; // 赋值 int left
            int bottom = (outputHeight - drawHeight) / 2; // 赋值 int bottom

            if (videoRotation == 0) { // 条件判断
                System.arraycopy(surfaceTextureMatrix, 0, textureMatrix, 0, 16); // 执行语句
            } else { // 否则分支
                Matrix.setIdentityM(rotationMatrix, 0); // 执行语句
                Matrix.translateM(rotationMatrix, 0, 0.5f, 0.5f, 0f); // 执行语句
                Matrix.rotateM(rotationMatrix, 0, videoRotation, 0f, 0f, 1f); // 执行语句
                Matrix.translateM(rotationMatrix, 0, -0.5f, -0.5f, 0f); // 执行语句
                Matrix.multiplyMM(textureMatrix, 0, surfaceTextureMatrix, 0, // 执行语句
                        rotationMatrix, 0); // 执行语句
            } // 结束代码块

            GLES20.glViewport(0, 0, outputWidth, outputHeight); // 执行语句
            GLES20.glClearColor(0f, 0f, 0f, 1f); // 执行语句
            GLES20.glClear(GLES20.GL_COLOR_BUFFER_BIT); // 执行语句
            GLES20.glViewport(left, bottom, drawWidth, drawHeight); // 执行语句
            GLES20.glUseProgram(program); // 执行语句
            GLES20.glActiveTexture(GLES20.GL_TEXTURE0); // 执行语句
            GLES20.glBindTexture(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, textureId); // 执行语句
            GLES20.glUniform1i(textureHandle, 0); // 执行语句
            GLES20.glUniformMatrix4fv(textureMatrixHandle, 1, false, // 执行语句
                    textureMatrix, 0); // 执行语句
            GLES20.glEnableVertexAttribArray(positionHandle); // 执行语句
            GLES20.glVertexAttribPointer(positionHandle, 2, GLES20.GL_FLOAT, // 执行语句
                    false, 0, positionBuffer); // 执行语句
            GLES20.glEnableVertexAttribArray(texCoordHandle); // 执行语句
            GLES20.glVertexAttribPointer(texCoordHandle, 2, GLES20.GL_FLOAT, // 执行语句
                    false, 0, texCoordBuffer); // 执行语句
            GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4); // 执行语句
            GLES20.glDisableVertexAttribArray(positionHandle); // 执行语句
            GLES20.glDisableVertexAttribArray(texCoordHandle); // 执行语句
            if (!EGL14.eglSwapBuffers(eglDisplay, eglSurface)) { // 条件判断
                Log.w(TAG, "live wallpaper eglSwapBuffers failed"); // 执行语句
            } // 结束代码块
        } // 结束代码块

        private void releasePlayer() { // 定义方法 releasePlayer
            prepared = false; // 赋值 prepared
            frameAvailable = false; // 赋值 frameAvailable
            choreographer.removeFrameCallback(frameCallback); // 执行语句
            framePosted = false; // 赋值 framePosted
            if (player != null) { // 条件判断
                try { // 异常捕获块
                    player.stop(); // 执行语句
                } catch (Exception ignored) { // 捕获并处理异常
                } // 结束代码块
                player.release(); // 执行语句
                player = null; // 赋值 player
            } // 结束代码块
        } // 结束代码块

        private void releaseEglSurface() { // 定义方法 releaseEglSurface
            if (eglDisplay != EGL14.EGL_NO_DISPLAY // 条件判断
                    && eglSurface != EGL14.EGL_NO_SURFACE) { // 执行语句
                EGL14.eglMakeCurrent(eglDisplay, EGL14.EGL_NO_SURFACE, // 执行语句
                        EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_CONTEXT); // 执行语句
                EGL14.eglDestroySurface(eglDisplay, eglSurface); // 执行语句
            } // 结束代码块
            eglSurface = EGL14.EGL_NO_SURFACE; // 赋值 eglSurface
        } // 结束代码块

        void release() { // 执行语句
            if (released) { // 条件判断
                return; // 返回结果
            } // 结束代码块
            released = true; // 赋值 released
            visible = false; // 赋值 visible
            releasePlayer(); // 调用 releasePlayer
            if (program != 0 && eglDisplay != EGL14.EGL_NO_DISPLAY) { // 条件判断
                EGL14.eglMakeCurrent(eglDisplay, eglSurface, eglSurface, eglContext); // 执行语句
                GLES20.glDeleteProgram(program); // 执行语句
                program = 0; // 赋值 program
            } // 结束代码块
            if (textureId != 0 && eglDisplay != EGL14.EGL_NO_DISPLAY) { // 条件判断
                int[] textures = {textureId}; // 赋值 int[] textures
                GLES20.glDeleteTextures(1, textures, 0); // 执行语句
                textureId = 0; // 赋值 textureId
            } // 结束代码块
            if (surfaceTexture != null) { // 条件判断
                surfaceTexture.setOnFrameAvailableListener(null); // 执行语句
                surfaceTexture.release(); // 执行语句
                surfaceTexture = null; // 赋值 surfaceTexture
            } // 结束代码块
            if (videoSurface != null) { // 条件判断
                videoSurface.release(); // 执行语句
                videoSurface = null; // 赋值 videoSurface
            } // 结束代码块
            releaseEglSurface(); // 调用 releaseEglSurface
            if (eglDisplay != EGL14.EGL_NO_DISPLAY) { // 条件判断
                if (eglContext != EGL14.EGL_NO_CONTEXT) { // 条件判断
                    EGL14.eglDestroyContext(eglDisplay, eglContext); // 执行语句
                } // 结束代码块
                EGL14.eglTerminate(eglDisplay); // 执行语句
            } // 结束代码块
            eglContext = EGL14.EGL_NO_CONTEXT; // 赋值 eglContext
            eglDisplay = EGL14.EGL_NO_DISPLAY; // 赋值 eglDisplay
            eglConfig = null; // 赋值 eglConfig
            glReady = false; // 赋值 glReady
        } // 结束代码块
    } // 结束代码块
} // 结束代码块
